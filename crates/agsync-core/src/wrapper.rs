//! Stdio MCPs with a secret from `secrets.env` are written as a call to `agsync mcp-run`,
//! so the value never lands in the agent's config. This module finds the `agsync` path to
//! write there and marks the references `mcp-run` resolves in the command and args.

use std::path::{Path, PathBuf};

use crate::mcp::McpSpec;
use crate::secret::substitute;

/// What stands for `${VAR}` in the command and args of a wrapped entry. The agents expand
/// `${VAR}` themselves, so the reference `mcp-run` resolves needs a form they leave alone.
pub fn marker(var: &str) -> String {
    format!("$agsync{{{var}}}")
}

/// `text` with each marker back as `${VAR}`.
pub fn unmark(text: &str) -> String {
    text.replace("$agsync{", "${")
}

/// `text` with each marker replaced by `lookup` of its name.
pub fn resolve(text: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut parts = text.split("$agsync{");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let found = part
            .split_once('}')
            .and_then(|(var, rest)| Some((lookup(var)?, rest)));
        match found {
            Some((value, rest)) => {
                out.push_str(&value);
                out.push_str(rest);
            }
            None => {
                out.push_str("$agsync{");
                out.push_str(part);
            }
        }
    }
    out
}

/// The `agsync` CLI that agents can call by absolute path for as long as it stays
/// installed; `None` when there is none, and the secrets are written literally.
pub fn exe() -> Option<PathBuf> {
    let current = crate::paths::current_exe().ok()?;
    let cli = match current.file_stem()?.to_str()? {
        "agsync" => current,
        "agsync-desktop" => current.with_file_name(cli_name()),
        _ => return None,
    };
    // Inside an AppImage the CLI lives in a mount that changes on every run.
    let appimage = std::env::var_os("APPIMAGE").is_some();
    let appdir = std::env::var_os("APPDIR").map(PathBuf::from);
    if appimage && in_appimage_mount(&cli, appdir.as_deref(), &std::env::temp_dir()) {
        return installed_outside_appimage();
    }
    cli.is_file().then(|| stable(&cli))
}

/// Whether `cli` is inside the AppImage's mount: under `APPDIR`, in a `.mount_*` folder
/// (the runtime mounts in `/tmp`, or in `TMPDIR` when it is set), or under `tmp`.
fn in_appimage_mount(cli: &Path, appdir: Option<&Path>, tmp: &Path) -> bool {
    let mounted = cli
        .components()
        .any(|c| c.as_os_str().to_string_lossy().starts_with(".mount_"));
    mounted || appdir.is_some_and(|dir| cli.starts_with(dir)) || cli.starts_with(tmp)
}

/// The `agsync` already written in `spec`, the agent's entry of the MCP `name`: kept while
/// it works, so two installations (Scoop and the app) do not take turns rewriting it.
/// For an `imported` MCP, only an `agsync` whose `mcp-run` also finds imported MCPs.
pub fn kept(name: &str, spec: &McpSpec, imported: bool) -> anyhow::Result<Option<PathBuf>> {
    let McpSpec::Stdio { command, args, .. } = spec else {
        return Ok(None);
    };
    let wraps_name =
        args.first().is_some_and(|a| a == "mcp-run") && args.get(1).is_some_and(|a| a == name);
    let path = PathBuf::from(command);
    Ok((wraps_name && works(&path, imported)?).then_some(path))
}

/// Whether `path`, taken from a config other tools can edit, is the absolute path of a
/// regular file named `agsync` whose `mcp-run` knows the markers (and, with `imported`,
/// the imported MCPs file). Anything else is not read; a `.shim` next to it that is no file is
/// an error.
pub fn works(path: &Path, imported: bool) -> anyhow::Result<bool> {
    let named = path.is_absolute()
        && path
            .file_stem()
            .is_some_and(|stem| stem.eq_ignore_ascii_case("agsync"));
    if !named || !path.is_file() {
        return Ok(false);
    }
    crate::regular::check(&path.with_extension("shim"))?;
    Ok(knows_markers(path, imported))
}

/// The path of the `agsync` that `spec`, the agent's entry of the MCP `name`, calls as
/// `mcp-run`; `None` for any other entry.
pub fn wrapped_exe(name: &str, spec: &McpSpec) -> Option<PathBuf> {
    let McpSpec::Stdio { command, args, .. } = spec else {
        return None;
    };
    let wraps_name =
        args.first().is_some_and(|a| a == "mcp-run") && args.get(1).is_some_and(|a| a == name);
    let path = PathBuf::from(command);
    (wraps_name && path.is_absolute()).then_some(path)
}

/// Whether the program at `path` is a file whose `mcp-run` knows the markers, and with
/// `imported` also reads the imported MCPs file (the file name is in every such binary). It
/// is only read, never run: the path comes from a config other tools can edit.
fn knows_markers(path: &Path, imported: bool) -> bool {
    // A Scoop shim is a small launcher; the program is the one its `.shim` file names.
    let target = std::fs::read_to_string(path.with_extension("shim"))
        .ok()
        .and_then(|shim| shim_target(&shim))
        .filter(|target| path.is_file() && target.is_file());
    let has = |bytes: &[u8], mark: &[u8]| bytes.windows(mark.len()).any(|w| w == mark);
    std::fs::read(target.as_deref().unwrap_or(path)).is_ok_and(|bytes| {
        has(&bytes, b"$agsync{")
            && (!imported || has(&bytes, crate::paths::IMPORTED_MCPS_FILE.as_bytes()))
    })
}

/// The `path = "..."` line of a Scoop `.shim` file.
fn shim_target(shim: &str) -> Option<PathBuf> {
    let line = shim.lines().find_map(|l| l.strip_prefix("path"))?;
    let value = line.trim_start().strip_prefix('=')?.trim();
    Some(PathBuf::from(value.trim_matches('"')))
}

fn cli_name() -> &'static str {
    if cfg!(windows) {
        "agsync.exe"
    } else {
        "agsync"
    }
}

fn installed_outside_appimage() -> Option<PathBuf> {
    let home = crate::paths::home().ok()?;
    [
        home.join(".local").join("bin").join("agsync"),
        PathBuf::from("/usr/local/bin/agsync"),
        PathBuf::from("/usr/bin/agsync"),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

/// The path that survives an update: Scoop's shim instead of the versioned app folder,
/// WinGet's link instead of the package folder. `cli` itself otherwise.
fn stable(cli: &Path) -> PathBuf {
    let parts: Vec<_> = cli.components().collect();
    let under = |first: &str, second: Option<&str>| {
        let is = |i: usize, name: &str| {
            parts
                .get(i)
                .is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(name))
        };
        let at = (0..parts.len()).find(|&i| is(i, first) && second.is_none_or(|s| is(i + 1, s)))?;
        Some(parts.get(..at)?.iter().collect::<PathBuf>())
    };
    let scoop = under("apps", Some("agsync")).map(|root| root.join("shims").join(cli_name()));
    let winget = under("WinGet", Some("Packages"))
        .map(|root| root.join("WinGet").join("Links").join(cli_name()));
    [scoop, winget]
        .into_iter()
        .flatten()
        .find(|path| path.is_file())
        .unwrap_or_else(|| cli.to_path_buf())
}

/// Each `${VAR}` of `text` for which `from_file` is true becomes a marker; the others go
/// through `other`.
pub fn mark(
    text: &str,
    from_file: impl Fn(&str) -> bool,
    other: impl Fn(&str) -> Option<String>,
) -> String {
    substitute(text, |var| match from_file(var) {
        true => Some(marker(var)),
        false => other(var),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_resolve_only_known_names() {
        let lookup = |var: &str| (var == "A").then(|| "1".to_string());
        assert_eq!(resolve("x=$agsync{A},$agsync{B}", lookup), "x=1,$agsync{B}");
        assert_eq!(unmark(&marker("A")), "${A}");
    }

    #[test]
    fn an_appimage_mount_is_found_even_when_tmpdir_is_not_tmp() {
        let tmp = Path::new("/home/u/tmp");
        let cli = Path::new("/tmp/.mount_agsyncAbC/usr/bin/agsync");
        assert!(in_appimage_mount(cli, None, tmp));
        let by_dir = Path::new("/opt/mnt/usr/bin/agsync");
        assert!(in_appimage_mount(by_dir, Some(Path::new("/opt/mnt")), tmp));
        assert!(in_appimage_mount(
            Path::new("/home/u/tmp/x/agsync"),
            None,
            tmp
        ));
        let installed = Path::new("/home/u/.local/bin/agsync");
        assert!(!in_appimage_mount(
            installed,
            Some(Path::new("/opt/mnt")),
            tmp
        ));
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_fifo_as_a_shim_is_an_error_and_never_read() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let exe = tmp.path().join(cli_name());
        touch(&exe);
        let shim = exe.with_extension("shim");
        let made = crate::process::command("mkfifo").arg(&shim).status();
        assert!(made.unwrap().success());
        let error = works(&exe, false).unwrap_err().to_string();
        assert!(error.contains(&shim.display().to_string()), "{error}");
    }

    #[test]
    fn a_path_is_kept_by_what_the_file_holds_following_a_scoop_shim() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let shim = tmp.path().join(cli_name());
        touch(&shim);
        assert!(!knows_markers(&shim, false));
        let real = tmp.path().join("app").join(cli_name());
        touch(&real);
        std::fs::write(&real, "..$agsync{..").unwrap();
        assert!(knows_markers(&real, false));
        let line = format!("path = \"{}\"\r\n", real.display());
        std::fs::write(shim.with_extension("shim"), line).unwrap();
        assert!(knows_markers(&shim, false));
    }

    #[test]
    fn an_imported_mcp_keeps_only_a_path_that_reads_the_imports_file() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let exe = tmp.path().join(cli_name());
        std::fs::write(&exe, "..$agsync{..").unwrap();
        assert!(knows_markers(&exe, false));
        assert!(!knows_markers(&exe, true));
        let both = format!("..$agsync{{..{}..", crate::paths::IMPORTED_MCPS_FILE);
        std::fs::write(&exe, both).unwrap();
        assert!(knows_markers(&exe, true));
    }

    /// Scoop and WinGet keep the program in a folder an update replaces.
    #[test]
    fn scoop_and_winget_give_the_path_that_survives_an_update() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let root = tmp.path();
        let cases = [
            ("scoop/apps/agsync/0.24.1", "scoop/shims"),
            ("WinGet/Packages/Chamoouske.agsync_x", "WinGet/Links"),
        ];
        for (installed, link) in cases {
            let cli = root.join(installed).join(cli_name());
            touch(&cli);
            assert_eq!(stable(&cli), cli, "without the link");
            let link = root.join(link).join(cli_name());
            touch(&link);
            assert_eq!(stable(&cli), link);
        }
        let plain = root.join("bin").join(cli_name());
        touch(&plain);
        assert_eq!(stable(&plain), plain);
    }
}
