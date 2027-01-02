//! `<data>/logs/check.log`: one line per `agsync check` event, renamed to `.1` past 1 MB.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;

use crate::paths::Dirs;

const MAX_BYTES: u64 = 1024 * 1024;

/// Where the log lives.
pub fn path(dirs: &Dirs) -> PathBuf {
    dirs.logs().join("check.log")
}

/// Appends `<UTC time> <text>`. The lines after the first of `text` are indented, so only the
/// line that opens an event starts with a time. A log that cannot be written never fails the check.
pub fn write(dirs: &Dirs, text: &str) {
    let text = crate::secret::redact_for_log(text, &dirs.config);
    let text = text.replace('\n', "\n  ");
    let line = format!("{} {text}\n", utc_now());
    if let Err(e) = append(&path(dirs), &line, MAX_BYTES) {
        crate::say::err!("aviso: gravar check.log falhou: {e:#}");
    }
}

/// Appends `line` to `path`, creating its folder. A log that would pass `max` bytes is
/// first renamed to `<path>.1`, replacing the older one. The desktop app keeps its log the same way.
///
/// The rotated name is `path.with_extension("log.1")`, so `path` must end in `.log`: an
/// `app.txt` would rotate to `app.log.1`. When a third log needs this, it belongs in a module of
/// its own.
pub fn append(path: &Path, line: &str, max: u64) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        crate::own::check_folder(dir)?;
        crate::own::create_dir_all(dir).with_context(|| format!("criar {}", dir.display()))?;
    }
    // Before rotating, which would move a link aside.
    crate::regular::check_own(path)?;
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size + line.len() as u64 > max && size > 0 {
        std::fs::rename(path, path.with_extension("log.1"))
            .with_context(|| format!("renomear {}", path.display()))?;
    }
    let mut file = crate::regular::open_own(path, std::fs::OpenOptions::new().append(true))?;
    file.write_all(line.as_bytes())
        .with_context(|| format!("gravar {}", path.display()))
}

/// When the last event of `check.log` was written: the UTC time that leads its last event. It is
/// the answer to "when did a check last run", whether it reached the remote or failed. An event
/// can span lines (an error carries git's stderr), so the lines without a time are skipped. The
/// rotated `check.log.1` answers when the current file has no event yet. `None` without a log.
pub fn last_event(dirs: &Dirs) -> Option<String> {
    let current = path(dirs);
    let rotated = current.with_extension("log.1");
    [current, rotated].iter().find_map(|file| last_time(file))
}

fn last_time(file: &Path) -> Option<String> {
    let text = crate::regular::read_to_string(file).ok()?;
    text.lines().rev().find_map(time_of)
}

fn time_of(line: &str) -> Option<String> {
    let time = line.split(' ').next()?;
    is_utc(time).then(|| time.to_string())
}

/// Whether `time` is shaped as `YYYY-MM-DDTHH:MM:SSZ`, digit by digit.
pub(crate) fn is_utc(time: &str) -> bool {
    let shape = b"0000-00-00T00:00:00Z";
    time.len() == shape.len()
        && time.bytes().zip(shape).all(|(c, &s)| match s {
            b'0' => c.is_ascii_digit(),
            _ => c == s,
        })
}

/// Current time as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_now() -> String {
    utc_of(SystemTime::now())
}

/// Last second of the year 9999: past it a date does not fit `YYYY-MM-DDTHH:MM:SSZ`.
const MAX_SECS: u64 = 253_402_300_799;

/// `secs` since 1970 as `YYYY-MM-DDTHH:MM:SSZ`; `None` past the year 9999, which only a broken
/// or crafted value reaches.
pub fn utc_of_secs(secs: u64) -> Option<String> {
    (secs <= MAX_SECS).then(|| utc(secs))
}

/// `time` as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_of(time: SystemTime) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    utc(secs)
}

fn utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let (y, m, d) = civil(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Days since 1970-01-01 to (year, month, day), after Howard Hinnant's `civil_from_days`.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_past_the_year_9999_has_no_text() {
        assert_eq!(utc_of_secs(0).as_deref(), Some("1970-01-01T00:00:00Z"));
        assert_eq!(
            utc_of_secs(MAX_SECS).as_deref(),
            Some("9999-12-31T23:59:59Z")
        );
        assert_eq!(utc_of_secs(MAX_SECS + 1), None);
    }

    #[test]
    fn formats_utc_dates() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_794_571_199), "2026-11-13T11:59:59Z");
    }

    #[test]
    fn the_last_event_is_the_time_of_the_last_line() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        };
        assert_eq!(last_event(&dirs), None, "sem log");
        let file = path(&dirs);
        append(&file, "2026-11-29T10:00:00Z sem novidade em abc\n", 1 << 20).unwrap();
        append(
            &file,
            "2026-11-29T10:15:00Z remoto inacessível, nada mudou: x\n\n",
            1 << 20,
        )
        .unwrap();
        assert_eq!(
            last_event(&dirs).as_deref(),
            Some("2026-11-29T10:15:00Z"),
            "uma tentativa que não alcançou o remoto também é um check"
        );
    }

    #[test]
    fn the_last_event_falls_back_to_the_rotated_log_and_ignores_junk() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        };
        let file = path(&dirs);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(
            file.with_extension("log.1"),
            "2026-11-28T09:00:00Z nada aplicável\n",
        )
        .unwrap();
        std::fs::write(&file, "isto não é um log\n").unwrap();
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-11-28T09:00:00Z"));
    }

    #[test]
    fn a_failed_check_with_a_multi_line_error_still_gives_its_time() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write_log(
            &dirs,
            "check.log",
            "2026-11-30T09:00:00Z sem novidade em 8d41e07\n\
             2026-11-30T10:00:00Z erro: git ls-remote falhou: fatal: Could not read from remote repository.\n\
             \n\
             Please make sure you have the correct access rights\n\
             and the repository exists.\n",
        );
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-11-30T10:00:00Z"));
    }

    #[test]
    fn a_time_quoted_inside_an_error_is_not_the_time_of_the_check() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        let before = utc_now();
        write(
            &dirs,
            "erro: git falhou: remote:\n2099-01-01T00:00:00Z forjado\n  2099-01-02T00:00:00Z recuado",
        );
        let after = utc_now();
        let time = last_event(&dirs).expect("um erro é uma tentativa");
        assert!(before <= time && time <= after, "{time}");
    }

    #[test]
    fn a_word_only_shaped_like_a_time_is_not_a_time() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write_log(
            &dirs,
            "check.log",
            "2026-12-01T08:00:00Z sem novidade em abc\nabcd-ef-ghTxxxxxxxxZ lixo\n",
        );
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-12-01T08:00:00Z"));
    }

    fn test_dirs(tmp: &crate::tmp::TempDir) -> Dirs {
        Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        }
    }

    fn write_log(dirs: &Dirs, name: &str, content: &str) {
        let dir = path(dirs).parent().unwrap().to_path_buf();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), content).unwrap();
    }

    #[test]
    fn a_single_error_line_gives_its_time() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write_log(
            &dirs,
            "check.log",
            "2026-12-01T08:30:00Z erro: git ls-remote falhou: timeout\n",
        );
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-12-01T08:30:00Z"));
    }

    #[test]
    fn a_log_with_only_an_error_through_write_gives_a_time() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        let before = utc_now();
        write(&dirs, "erro: fatal: x\n\nlinha sem horário");
        let after = utc_now();
        let time = last_event(&dirs).expect("um erro é uma tentativa");
        assert!(before <= time && time <= after, "{time}");
    }

    #[test]
    fn an_accented_event_is_written_as_utf8_and_gives_its_time() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write(
            &dirs,
            "remoto inacessível, nada mudou: não há conexão\núltima tentativa",
        );
        let text = std::fs::read_to_string(path(&dirs)).unwrap();
        assert!(
            text.contains(" remoto inacessível, nada mudou: não há conexão\n  última tentativa\n"),
            "{text}"
        );
        assert!(is_utc(&text[..20]), "{text}");
        assert_eq!(last_event(&dirs).as_deref(), Some(&text[..20]));
    }

    #[test]
    fn a_crlf_log_gives_the_time_of_the_last_event() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write_log(
            &dirs,
            "check.log",
            "2026-12-01T08:00:00Z sem novidade em abc\r\n\
             2026-12-01T09:00:00Z erro: git falhou: fatal\r\n\
             \r\n\
             Please make sure you have the correct access rights\r\n",
        );
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-12-01T09:00:00Z"));
    }

    #[test]
    fn a_multi_line_error_in_the_current_log_wins_over_the_rotated_one() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write_log(
            &dirs,
            "check.log.1",
            "2026-11-20T07:00:00Z sem novidade em abc\n",
        );
        write_log(
            &dirs,
            "check.log",
            "2026-12-01T09:00:00Z erro: git falhou: fatal\n\nand the repository exists.\n",
        );
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-12-01T09:00:00Z"));
    }

    #[test]
    fn an_empty_or_blank_log_has_no_event() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        assert_eq!(last_event(&dirs), None, "sem arquivo");
        write_log(&dirs, "check.log", "");
        assert_eq!(last_event(&dirs), None, "arquivo vazio");
        write_log(&dirs, "check.log", "\n\n  \n");
        assert_eq!(last_event(&dirs), None, "só linhas em branco");
    }

    #[test]
    fn a_line_with_a_malformed_time_is_not_an_event() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = test_dirs(&tmp);
        write_log(
            &dirs,
            "check.log",
            "2026-12-01T09:00:00Z sem novidade\n2026-12-01 09:00:00 erro\n2026-12-01T09:00:00 erro\n",
        );
        assert_eq!(last_event(&dirs).as_deref(), Some("2026-12-01T09:00:00Z"));
    }
    #[test]
    fn a_line_of_the_check_log_never_holds_a_secret() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let dirs = Dirs {
            config: tmp.path().join("config"),
            data: tmp.path().join("data"),
        };
        std::fs::create_dir_all(&dirs.config).unwrap();
        // a value of secrets.env that this process never resolved, and one it did
        std::fs::write(
            crate::secret::file_path(&dirs.config),
            "AGSYNC_TEST_CHECKLOG_FILE=so-do-arquivo-cl1
",
        )
        .unwrap();
        let name = "AGSYNC_TEST_CHECKLOG_ENV";
        unsafe { std::env::set_var(name, "so-do-ambiente-cl2") };
        let _ = crate::secret::Secrets::default().lookup(name);
        unsafe { std::env::remove_var(name) };

        write(
            &dirs,
            "remoto inacessível: so-do-arquivo-cl1, so-do-ambiente-cl2 e https://dono:ghp_cl3tok@h.io/r.git/",
        );
        write(&dirs, "sem novidade em 8d41e07");
        let log = std::fs::read_to_string(path(&dirs)).unwrap();
        for secret in ["so-do-arquivo-cl1", "so-do-ambiente-cl2", "ghp_cl3tok"] {
            assert!(!log.contains(secret), "{log}");
        }
        assert!(
            log.contains("remoto inacessível: ***, *** e https://***@h.io/r.git/"),
            "{log}"
        );
        assert!(
            log.contains("sem novidade em 8d41e07"),
            "o resto fica igual: {log}"
        );
    }

    #[test]
    fn a_log_that_is_a_link_is_refused_and_not_rotated() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let (log, target) = (tmp.path().join("check.log"), tmp.path().join("target"));
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&target, &log);
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(&target, &log);
        // Windows without developer mode cannot make links.
        if linked.is_err() {
            return;
        }
        // Broken first, then to a file already past the limit.
        for old in [None, Some("valor-antigo\n")] {
            if let Some(old) = old {
                std::fs::write(&target, old).unwrap();
            }
            let error = append(&log, "aaaa\n", 4).unwrap_err().to_string();
            assert!(error.contains("check.log é um link"), "{error}");
            assert_eq!(std::fs::read_to_string(&target).ok().as_deref(), old);
            assert!(log.is_symlink());
            assert!(!log.with_extension("log.1").exists());
        }
    }

    #[test]
    fn rotates_to_dot_one_past_the_limit() {
        let tmp = crate::tmp::TempDir::new("agsync-test").unwrap();
        let log = tmp.path().join("logs").join("check.log");
        append(&log, "aaaa\n", 12).unwrap();
        append(&log, "bbbb\n", 12).unwrap();
        append(&log, "cccc\n", 12).unwrap();
        let old = tmp.path().join("logs").join("check.log.1");
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "aaaa\nbbbb\n");
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "cccc\n");
        append(&log, "dddd\n", 12).unwrap();
        append(&log, "eeee\n", 12).unwrap();
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "cccc\ndddd\n");
    }
}
