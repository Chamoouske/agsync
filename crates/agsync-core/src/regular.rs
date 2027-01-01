//! Reading a file of the config dir that may not be a file: opening a FIFO blocks until
//! someone writes to it, and a link to `/dev/zero` never ends.

use std::io;
use std::path::Path;

/// An error for what is there and is not a regular file, naming it. Ask before opening: a
/// missing file is fine.
pub fn check(path: &Path) -> anyhow::Result<()> {
    let other = std::fs::metadata(path).is_ok_and(|found| !found.is_file());
    anyhow::ensure!(!other, "{} não é um arquivo comum", path.display());
    Ok(())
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
