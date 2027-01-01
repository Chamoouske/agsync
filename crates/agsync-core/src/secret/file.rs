//! `secrets.env` on disk: private permissions and line-preserving updates.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Context;
use serde::Serialize;

use super::{parse, parse_line, valid_name};

/// Sets `name=value` in the file, keeping every other line as it was. A link stays one: the file
/// it leads to is rewritten, and on Unix keeps its owner and permissions.
pub fn set(path: &Path, name: &str, value: &str) -> anyhow::Result<()> {
    if !valid_name(name) {
        anyhow::bail!("nome '{name}' inválido (use letras, números e _)");
    }
    if value.contains('\n') || value.contains('\r') {
        anyhow::bail!("o valor não pode ter quebra de linha");
    }
    let _lock = lock(path)?;
    let is_link = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
    // Of a link, what is read and written is what it leads to, never the link itself.
    let file = if is_link {
        std::fs::canonicalize(path).with_context(|| {
            format!(
                "{} é um link que não leva a um arquivo; nada foi gravado",
                path.display()
            )
        })?
    } else {
        path.to_path_buf()
    };
    let (old, roots_alone, owner) = match crate::regular::read_owned(&file) {
        Ok(found) => found,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (String::new(), false, 0),
        Err(e) => return Err(e).with_context(|| format!("ler {}", path.display())),
    };
    // Here too: in a folder of theirs the new file would be root's, and the owner would lose it.
    super::refuse_anothers(path, owner)?;
    let text = with_value(&old, name, value);
    // Windows has no owner or mode to keep: the file gets the same private ACL as any other.
    if is_link && cfg!(unix) {
        return crate::atomic::write_user_file(&file, text.as_bytes());
    }
    // Only root reads it, through a folder that is a link: what it holds stays root's.
    write_owned(
        &file,
        text.as_bytes(),
        !roots_alone && !crate::own::is_root(&file),
        owner,
    )
}

/// Holds `secrets.env.lock` until dropped, so that reading and rewriting the file is one step
/// for every thread and process. The system also releases it if the process dies.
fn lock(path: &Path) -> anyhow::Result<File> {
    let parent = path.parent().context("caminho sem pasta pai")?;
    crate::own::create_dir_all(parent)
        .with_context(|| format!("criar pasta {}", parent.display()))?;
    let lock = path.with_extension("env.lock");
    let file = crate::regular::open_own(&lock, std::fs::OpenOptions::new().write(true))?;
    file.lock()
        .with_context(|| format!("travar {}", lock.display()))?;
    Ok(file)
}

/// One name in `secrets.env`; the value never leaves the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecretEntry {
    pub name: String,
    /// False when the line is `NAME=` with nothing after it.
    pub defined: bool,
}

/// Names in the file, sorted, and whether each has a value.
pub fn list(path: &Path) -> anyhow::Result<Vec<SecretEntry>> {
    let text = match crate::regular::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e).with_context(|| format!("ler {}", path.display())),
    };
    Ok(parse(&text)
        .into_iter()
        .map(|(name, value)| SecretEntry {
            name,
            defined: !value.is_empty(),
        })
        .collect())
}

/// Names defined in the file, sorted.
pub fn names(path: &Path) -> anyhow::Result<Vec<String>> {
    Ok(list(path)?.into_iter().map(|entry| entry.name).collect())
}

/// `text` with the first `name=` line replaced (later ones dropped), or the line appended.
fn with_value(text: &str, name: &str, value: &str) -> String {
    let mut out = String::new();
    let mut done = false;
    for line in text.lines() {
        let same = parse_line(line).is_some_and(|(n, _)| n == name);
        if same && done {
            continue;
        }
        if same {
            out.push_str(&format!("{name}={value}\n"));
            done = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !done {
        out.push_str(&format!("{name}={value}\n"));
    }
    out
}

/// Writes the file so only the current user can read it, then renames it in place.
///
/// Linux: mode 0600. Windows: a protected DACL with one entry for the current user,
/// set through the Win32 API (see `acl.rs`).
pub fn write_private(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    write_owned(path, bytes, !crate::own::is_root(path), 0)
}

/// [`write_private`]; `give` hands the file to the user who owns the folder, unless what it
/// holds came from a file of `owner`, a third person: then nothing is written.
fn write_owned(path: &Path, bytes: &[u8], give: bool, owner: u32) -> anyhow::Result<()> {
    let parent = path.parent().context("caminho sem pasta pai")?;
    crate::own::create_dir_all(parent)
        .with_context(|| format!("criar pasta {}", parent.display()))?;
    let name = path.file_name().context("caminho sem nome de arquivo")?;
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let tmp = parent.join(format!(
        ".{}.tmp-{}-{}",
        name.to_string_lossy(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    // A run that died with the same process id may have left this name.
    let _ = std::fs::remove_file(&tmp);
    let result = write_then_rename(&tmp, path, bytes, give, owner);
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result?;
    restrict(path)
}

fn write_then_rename(
    tmp: &Path,
    path: &Path,
    bytes: &[u8],
    give: bool,
    owner: u32,
) -> anyhow::Result<()> {
    let mut file = create_private(tmp)?;
    if give {
        anyhow::ensure!(
            !crate::own::is_anothers(tmp, owner),
            "{} leva a um arquivo de outro usuário, e o sudo entregaria a você o que ele guarda. \
             Nada foi gravado: troque por um arquivo seu ou peça ao dono para rodar o comando",
            path.display()
        );
        crate::own::give(tmp);
    }
    file.write_all(bytes)
        .with_context(|| format!("gravar {}", tmp.display()))?;
    // Without this a power loss after the rename can leave the file empty.
    file.sync_all()
        .with_context(|| format!("sincronizar {}", tmp.display()))?;
    drop(file);
    std::fs::rename(tmp, path).with_context(|| format!("renomear para {}", path.display()))
}

/// Creates `dir` if needed and makes it reachable by the current user only.
///
/// Linux: mode 0700. Windows: a protected DACL with one inheritable entry for the
/// current user, so files copied in later get it too.
pub fn private_dir(dir: &Path) -> anyhow::Result<()> {
    crate::own::check_folder(dir)?;
    crate::own::create_dir_all(dir).with_context(|| format!("criar pasta {}", dir.display()))?;
    #[cfg(unix)]
    {
        crate::atomic::close(dir, 0o700, dir)
            .with_context(|| format!("chmod 700 {}", dir.display()))
    }
    #[cfg(windows)]
    {
        super::acl::restrict_dir(dir)
    }
}

/// How to close a `secrets.env` that is a link, open to others: on Unix [`set`] keeps the mode of
/// its file, so only `chmod` does. `None` without a link, on Windows and on a disk that refuses
/// `chmod`, where what is said of any file holds.
pub fn chmod_fix(path: &Path) -> Option<String> {
    let is_link = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
    if !cfg!(unix) || !is_link {
        return None;
    }
    let target = std::fs::canonicalize(path).ok()?;
    if !crate::atomic::keeps_private(target.parent()?) {
        return None;
    }
    let home = crate::paths::home().map(|home| home.display().to_string());
    let target = target.display().to_string();
    let word = crate::doctor::shell_word(&target, &home.unwrap_or_default());
    Some(format!("rode `chmod 600 {word}`"))
}

/// True if only the current user can access the file or folder.
pub fn is_private(path: &Path) -> anyhow::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(path)?.permissions().mode();
        Ok(mode & 0o077 == 0)
    }
    #[cfg(windows)]
    {
        super::acl::is_private(path)
    }
}

#[cfg(unix)]
fn create_private(path: &Path) -> anyhow::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("criar {}", path.display()))
}

#[cfg(windows)]
fn create_private(path: &Path) -> anyhow::Result<File> {
    let file = File::create_new(path).with_context(|| format!("criar {}", path.display()))?;
    super::acl::restrict(path)?;
    Ok(file)
}

#[cfg(unix)]
fn restrict(path: &Path) -> anyhow::Result<()> {
    let parent = path.parent().context("caminho sem pasta pai")?;
    crate::atomic::close(path, 0o600, parent)
        .with_context(|| format!("chmod 600 {}", path.display()))
}

#[cfg(windows)]
fn restrict(path: &Path) -> anyhow::Result<()> {
    super::acl::restrict(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmp::TempDir;

    #[cfg(unix)]
    #[test]
    fn a_refused_chmod_stops_only_on_a_disk_that_keeps_files_private() {
        use crate::atomic::tests::{OPEN_DISK, REFUSAL};
        const EPERM: i32 = 1;
        let tmp = TempDir::new("agsync-test").unwrap();
        let file = tmp.path().join("secrets.env");
        for open_disk in [true, false] {
            OPEN_DISK.set(open_disk);
            REFUSAL.set(Some(EPERM));
            assert_eq!(set(&file, "A", "1").is_ok(), open_disk);
            REFUSAL.set(Some(EPERM));
            assert_eq!(private_dir(&tmp.path().join("backups")).is_ok(), open_disk);
        }
        OPEN_DISK.set(false);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "A=1\n");
    }

    /// `false` when this user may not create symlinks, as on Windows without developer mode.
    fn symlink(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, link);
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(target, link);
        if let Err(e) = &made {
            eprintln!("SKIP: sem symlink: {e}");
        }
        made.is_ok()
    }

    fn is_link(path: &Path) -> bool {
        std::fs::symlink_metadata(path).unwrap().is_symlink()
    }

    #[test]
    fn set_refuses_a_link_as_its_lock_and_creates_nothing() {
        let dir = TempDir::new("agsync-test").unwrap();
        let (file, target) = (dir.path().join("secrets.env"), dir.path().join("target"));
        if !symlink(&target, &dir.path().join("secrets.env.lock")) {
            return;
        }
        let error = set(&file, "A", "1").unwrap_err().to_string();
        assert!(error.contains("secrets.env.lock é um link"), "{error}");
        assert!(!target.exists() && !file.exists());
    }

    #[test]
    fn set_through_a_link_keeps_it_and_writes_the_file_behind_it() {
        let dir = TempDir::new("agsync-test").unwrap();
        let (real, cfg) = (dir.path().join("real"), dir.path().join("cfg"));
        std::fs::create_dir_all(&real).unwrap();
        std::fs::create_dir_all(&cfg).unwrap();
        let (target, link) = (real.join("shared.env"), cfg.join("secrets.env"));
        std::fs::write(&target, "A=1\n").unwrap();
        #[cfg(unix)]
        let mode = |bits| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(bits)).unwrap()
        };
        #[cfg(unix)]
        mode(0o640);
        if !symlink(&target, &link) {
            return;
        }
        set(&link, "B", "2").unwrap();
        assert!(is_link(&link));
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "A=1\nB=2\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let kept = std::fs::metadata(&target).unwrap().permissions().mode();
            assert_eq!(kept & 0o777, 0o640);
        }
    }

    #[test]
    fn set_through_a_link_to_no_file_writes_nothing() {
        let dir = TempDir::new("agsync-test").unwrap();
        let link = dir.path().join("secrets.env");
        let target = dir.path().join("gone.env");
        if !symlink(&target, &link) {
            return;
        }
        let error = format!("{:#}", set(&link, "B", "2").unwrap_err());
        assert!(error.contains(&link.display().to_string()), "{error}");
        assert!(is_link(&link) && !target.exists());
    }

    #[test]
    fn set_keeps_other_lines() {
        let text = "# team secrets\nA=1\n\nB=2\nA=dup\n";
        assert_eq!(
            with_value(text, "A", "new"),
            "# team secrets\nA=new\n\nB=2\n"
        );
        assert_eq!(with_value(text, "C", "3"), format!("{text}C=3\n"));
        assert_eq!(with_value("", "C", "3"), "C=3\n");
    }

    #[test]
    fn file_is_private_and_round_trips() {
        let dir = TempDir::new("agsync-test").unwrap();
        let file = dir.path().join("cfg").join("secrets.env");
        set(&file, "TOKEN", "abc").unwrap();
        set(&file, "OTHER", "x=y").unwrap();
        set(&file, "TOKEN", "def").unwrap();
        assert_eq!(names(&file).unwrap(), ["OTHER", "TOKEN"]);
        assert_eq!(
            parse(&std::fs::read_to_string(&file).unwrap())["TOKEN"],
            "def"
        );
        assert!(is_private(&file).unwrap());
        assert!(set(&file, "bad name", "x").is_err());
        assert!(set(&file, "A", "x\ny").is_err());
        let mut left: Vec<_> = std::fs::read_dir(file.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        left.sort();
        assert_eq!(left, ["secrets.env", "secrets.env.lock"]);
    }

    #[test]
    fn writes_at_the_same_time_keep_every_name() {
        let dir = TempDir::new("agsync-test").unwrap();
        let file = dir.path().join("cfg").join("secrets.env");
        let writers = 8;
        for round in 0..5 {
            let gate = std::sync::Barrier::new(writers);
            std::thread::scope(|scope| {
                for n in 0..writers {
                    let (file, gate) = (&file, &gate);
                    scope.spawn(move || {
                        gate.wait();
                        set(file, &format!("R{round}_N{n}"), "v").unwrap();
                    });
                }
            });
        }
        assert_eq!(names(&file).unwrap().len(), 5 * writers);
        assert!(is_private(&file).unwrap());
    }

    #[test]
    fn list_has_names_and_flags_without_values() {
        let dir = TempDir::new("agsync-test").unwrap();
        let file = dir.path().join("secrets.env");
        std::fs::write(&file, "B=secret-b\nEMPTY=\n# A=no\nA=secret-a\n").unwrap();
        let entries = list(&file).unwrap();
        let entry = |name: &str, defined| SecretEntry {
            name: name.into(),
            defined,
        };
        assert_eq!(
            entries,
            [entry("A", true), entry("B", true), entry("EMPTY", false)]
        );
        let json = serde_json::to_string(&entries).unwrap();
        assert!(!json.contains("secret-"), "{json}");
        assert!(list(&dir.path().join("missing.env")).unwrap().is_empty());
    }

    #[test]
    fn private_dir_covers_files_copied_in() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path().join("backups");
        private_dir(&dir).unwrap();
        private_dir(&dir).unwrap();
        assert!(is_private(&dir).unwrap());
        let src = tmp.path().join("config.json");
        std::fs::write(&src, "{}").unwrap();
        let copy = dir.join("config.json.1");
        std::fs::copy(&src, &copy).unwrap();
        #[cfg(windows)]
        assert!(super::super::acl::only_user(&copy).unwrap());
    }
}
