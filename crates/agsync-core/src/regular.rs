//! Reading a file of the config dir that may not be a file: opening a FIFO blocks until
//! someone writes to it, and a link to `/dev/zero` never ends. And writing the files that
//! agsync makes for itself, never through a link.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

use anyhow::Context;

/// An error for what is there and is not a regular file, naming it. Ask before opening: a
/// missing file is fine.
pub fn check(path: &Path) -> anyhow::Result<()> {
    let other = std::fs::metadata(path).is_ok_and(|found| !found.is_file());
    anyhow::ensure!(!other, "{} não é um arquivo comum", path.display());
    Ok(())
}

/// [`check`], and an error for a link: through one that leads nowhere, a `sudo` run would create
/// its target as root, and through one to another file it would write there.
pub fn check_own(path: &Path) -> anyhow::Result<()> {
    check(path)?;
    anyhow::ensure!(
        !path.is_symlink(),
        "{} é um link; apague-o e rode de novo",
        path.display()
    );
    Ok(())
}

/// Opens a file that agsync makes for itself (lock, log), making it when missing. `options` says
/// how to write it, without `create`.
pub fn open_own(path: &Path, options: &OpenOptions) -> anyhow::Result<File> {
    let opening = || format!("abrir {}", path.display());
    loop {
        check_own(path)?;
        // `create_new` never follows a link, not even one made after the check above.
        match options.clone().create_new(true).open(path) {
            Ok(file) => {
                crate::own::give(path);
                return Ok(file);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e).with_context(opening),
        }
        match options.open(path) {
            // Renamed away meanwhile (a log being rotated): make it again.
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            opened => return opened.with_context(opening),
        }
    }
}

/// `std::fs::read_to_string` of a regular file; anything else is an error, never read.
pub fn read_to_string(path: &Path) -> io::Result<String> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::other("não é um arquivo comum"));
    }
    std::fs::read_to_string(path)
}

/// [`read_to_string`], whether the file is root's alone (of root, and closed to others by its own
/// mode or by a folder of root) and its owner (root where there is none). All are asked of the
/// file that was read.
#[cfg(unix)]
pub fn read_owned(path: &Path) -> io::Result<(String, bool, u32)> {
    use std::io::Read;
    use std::os::unix::fs::MetadataExt;

    let real = std::fs::canonicalize(path)?;
    // Before opening: a FIFO blocks.
    if !std::fs::metadata(&real)?.is_file() {
        return Err(io::Error::other("não é um arquivo comum"));
    }
    let mut file = std::fs::File::open(&real)?;
    let found = file.metadata()?;
    let shut = |folder: &Path| {
        std::fs::metadata(folder).is_ok_and(|m| m.uid() == 0 && m.mode() & 0o001 == 0)
    };
    let alone =
        found.uid() == 0 && (found.mode() & 0o004 == 0 || real.ancestors().skip(1).any(shut));
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok((text, alone, found.uid()))
}

#[cfg(not(unix))]
pub fn read_owned(path: &Path) -> io::Result<(String, bool, u32)> {
    Ok((read_to_string(path)?, false, 0))
}
