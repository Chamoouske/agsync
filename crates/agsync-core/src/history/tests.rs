use super::*;
use crate::tmp::TempDir;

fn dirs(tmp: &TempDir) -> Dirs {
    let dirs = Dirs {
        config: tmp.path().join("config"),
        data: tmp.path().join("data"),
    };
    std::fs::create_dir_all(&dirs.config).unwrap();
    std::fs::create_dir_all(&dirs.data).unwrap();
    dirs
}

fn configure(dirs: &Dirs) {
    std::fs::write(
        dirs.machine_file(),
        "repo = \"git@github.com:exemplo/agsync-config.git\"\nref = \"main\"\nprofiles = []\n",
    )
    .unwrap();
}

#[test]
fn a_machine_not_set_up_has_no_commits() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let view = load(&dirs).unwrap();
    assert!(!view.configured);
    assert_eq!(view.current, None);
    assert!(view.backups.is_empty() && view.checks.is_empty());
}

#[test]
fn the_commits_come_from_state_json_with_the_items_and_agents() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    std::fs::write(
        dirs.state_file(),
        r#"{"commit":"bbbb","previous":"aaaa","agents":{
            "claude":{"mcps":{"github":{"hash":"h"}},"skills":{"review":{"hash":"h"}}},
            "codex":{"mcps":{"github":{"hash":"h"}}},
            "hermes":{}}}"#,
    )
    .unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.current.as_ref().unwrap().sha, "bbbb");
    assert_eq!(view.previous.as_ref().unwrap().sha, "aaaa");
    assert_eq!(
        view.current.unwrap().committed_at,
        None,
        "sem snapshot no cache"
    );
    assert_eq!((view.items, view.agents), (3, 2));
}

#[test]
fn without_a_previous_commit_there_is_nothing_to_roll_back_to() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    std::fs::write(dirs.state_file(), r#"{"commit":"aaaa","agents":{}}"#).unwrap();
    let view = load(&dirs).unwrap();
    assert!(view.current.is_some());
    assert_eq!(view.previous, None);
}

#[test]
fn an_invalid_state_json_is_an_error_naming_it() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    std::fs::write(dirs.state_file(), "{").unwrap();
    let error = format!("{:#}", load(&dirs).unwrap_err());
    assert!(error.contains("state.json"), "{error}");
}

#[test]
fn backups_are_listed_newest_first_with_their_agent_and_file() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let backups = dirs.backups();
    std::fs::create_dir_all(backups.join("skill-review-1764590400000")).unwrap();
    for name in [
        "claude.json.1764504000000",
        "codex-config.toml.1764590460000",
        "shell-bash.1764590000000",
    ] {
        std::fs::write(backups.join(name), "").unwrap();
    }
    let view = load(&dirs).unwrap();
    let rows: Vec<(&str, Option<&str>, Option<&str>)> = view
        .backups
        .iter()
        .map(|b| (b.file.as_str(), b.agent.as_deref(), b.taken_at.as_deref()))
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                "codex-config.toml",
                Some("codex"),
                Some("2025-12-01T12:01:00Z")
            ),
            ("skill review", None, Some("2025-12-01T12:00:00Z")),
            ("perfil do bash", None, Some("2025-12-01T11:53:20Z")),
            ("claude.json", Some("claude"), Some("2025-11-30T12:00:00Z")),
        ]
    );
    assert!(view.backups[1].folder);
    assert_eq!(view.backups[0].name, "codex-config.toml.1764590460000");
    assert_eq!(view.backups_total, 4);
}

#[test]
fn backups_past_the_limit_are_counted_but_not_listed() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups()).unwrap();
    for i in 0..MAX_BACKUPS + 3 {
        std::fs::write(
            dirs.backups().join(format!("claude.json.{}", 1_000 + i)),
            "",
        )
        .unwrap();
    }
    let view = load(&dirs).unwrap();
    assert_eq!(view.backups.len(), MAX_BACKUPS);
    assert_eq!(view.backups_total, MAX_BACKUPS + 3);
    assert_eq!(
        view.backups[0].name,
        format!("claude.json.{}", 1_000 + MAX_BACKUPS + 2)
    );
}

#[cfg(unix)]
#[test]
fn a_fifo_as_the_check_log_is_not_read() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let log = checklog::path(&dirs);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    for file in [log.clone(), log.with_extension("log.1")] {
        let made = crate::process::command("mkfifo").arg(file).status();
        assert!(made.unwrap().success());
    }
    let (send, done) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let lines = load(&dirs).unwrap().checks.len();
        send.send((lines, checklog::last_event(&dirs)))
    });
    let read = done.recv_timeout(std::time::Duration::from_secs(20));
    assert_eq!(read.expect("reading blocked"), (0, None));
}

#[test]
fn check_lines_come_newest_first_with_a_level() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let log = checklog::path(&dirs);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(
        log.with_extension("log.1"),
        "2026-11-30T09:00:00Z sem novidade em abc\n",
    )
    .unwrap();
    std::fs::write(
        &log,
        "2026-12-01T10:00:00Z agsync 0.18.0 é a última versão\n\
         2026-12-01T10:00:01Z agsync: 3 mudanças pendentes (8d41e07); rode `agsync apply` (notificado)\n\
         2026-12-01T10:15:00Z remoto inacessível, nada mudou: fatal: x\n\
         2026-12-01T10:30:00Z agsync: agsync.yaml inválido no commit 8d41e07; veja `agsync status`\n\
         2026-12-01T10:45:00Z erro: ler machine.toml: x\n\
         linha solta\n\n",
    )
    .unwrap();
    let view = load(&dirs).unwrap();
    let levels: Vec<CheckLevel> = view.checks.iter().map(|c| c.level).collect();
    use CheckLevel::*;
    assert_eq!(levels, vec![Info, Error, Error, Error, Pending, Info, Info]);
    assert_eq!(view.checks[0].at, None);
    assert_eq!(view.checks[0].text, "linha solta");
    assert_eq!(view.checks[1].at.as_deref(), Some("2026-12-01T10:45:00Z"));
    assert_eq!(
        view.checks[6].text, "sem novidade em abc",
        "o log girado vem depois"
    );
}

#[test]
fn check_lines_stop_at_the_limit() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let lines: String = (0..MAX_CHECKS + 5)
        .map(|i| format!("2026-12-01T10:{:02}:00Z sem novidade em abc\n", i))
        .collect();
    let log = checklog::path(&dirs);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, lines).unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.checks.len(), MAX_CHECKS);
    assert_eq!(view.checks[0].at.as_deref(), Some("2026-12-01T10:24:00Z"));
}

#[test]
fn an_old_check_line_never_shows_a_secret_of_the_file() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::write(
        crate::secret::file_path(&dirs.config),
        "AGSYNC_TEST_HISTORY=valor-do-historico-h1\n",
    )
    .unwrap();
    let log = checklog::path(&dirs);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, "2026-12-01T10:00:00Z erro: valor-do-historico-h1\n").unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.checks[0].text, "erro: ***");
}

#[test]
fn a_backup_is_found_only_by_its_plain_name() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups()).unwrap();
    std::fs::write(dirs.backups().join("claude.json.1"), "").unwrap();
    std::fs::write(dirs.data.join("state.json"), "").unwrap();
    assert_eq!(
        backup_path(&dirs, "claude.json.1").unwrap(),
        dirs.backups().join("claude.json.1")
    );
    for bad in [
        "",
        ".",
        "..",
        "../state.json",
        "..\\state.json",
        "a/b",
        "C:x",
    ] {
        assert!(backup_path(&dirs, bad).is_err(), "{bad}");
    }
    let gone = format!(
        "{:#}",
        backup_path(&dirs, "codex-config.toml.2").unwrap_err()
    );
    assert!(gone.contains("não existe mais"), "{gone}");
}

#[test]
fn a_backup_without_millis_in_its_name_is_dated_by_its_time() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups().join("legacy-2026-12-01T10-00-00Z")).unwrap();
    std::fs::write(dirs.backups().join("claude.json.1000"), "").unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.backups[0].file, "sistema antigo (migrate-legacy)");
    assert!(view.backups[0].taken_at.is_some());
    assert_eq!(
        view.backups[1].name, "claude.json.1000",
        "o mais velho fica embaixo"
    );
}

#[test]
fn a_date_past_the_clock_is_left_out_instead_of_failing() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups()).unwrap();
    std::fs::write(dirs.backups().join("claude.json.99999999999999999999"), "").unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.backups[0].taken_at, None);
}

fn cache_entry(dirs: &Dirs, sha: &str, committed: Option<&str>) {
    let entry = crate::snapshot_cache::entry(
        &dirs.snapshot_cache(),
        "git@github.com:exemplo/agsync-config.git",
        sha,
    );
    std::fs::create_dir_all(entry.join("tree")).unwrap();
    std::fs::write(entry.join("used"), "").unwrap();
    if let Some(secs) = committed {
        std::fs::write(entry.join("committed"), secs).unwrap();
    }
}

#[test]
fn the_git_date_of_a_cached_snapshot_reaches_the_commits() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    cache_entry(&dirs, "bbbb", Some("1764590460\n"));
    cache_entry(&dirs, "aaaa", None);
    std::fs::write(
        dirs.state_file(),
        r#"{"commit":"bbbb","previous":"aaaa","agents":{}}"#,
    )
    .unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(
        view.current,
        Some(CommitView {
            sha: "bbbb".into(),
            committed_at: Some("2025-12-01T12:01:00Z".into())
        })
    );
    assert_eq!(view.previous.unwrap().committed_at, None);
}

#[test]
fn a_cache_entry_of_another_repo_gives_no_date() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    let entry =
        crate::snapshot_cache::entry(&dirs.snapshot_cache(), "git@x:outro/repo.git", "bbbb");
    std::fs::create_dir_all(entry.join("tree")).unwrap();
    std::fs::write(entry.join("used"), "").unwrap();
    std::fs::write(entry.join("committed"), "1764590460").unwrap();
    std::fs::write(dirs.state_file(), r#"{"commit":"bbbb","agents":{}}"#).unwrap();
    assert_eq!(load(&dirs).unwrap().current.unwrap().committed_at, None);
}

#[test]
fn an_incomplete_or_garbled_cache_entry_gives_no_date() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    cache_entry(&dirs, "bbbb", Some("1764590460"));
    let repo = "git@github.com:exemplo/agsync-config.git";
    let entry = crate::snapshot_cache::entry(&dirs.snapshot_cache(), repo, "bbbb");
    std::fs::remove_file(entry.join("used")).unwrap();
    cache_entry(&dirs, "cccc", Some("ontem"));
    std::fs::write(
        dirs.state_file(),
        r#"{"commit":"bbbb","previous":"cccc","agents":{}}"#,
    )
    .unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.current.unwrap().committed_at, None);
    assert_eq!(view.previous.unwrap().committed_at, None);
}

#[test]
fn a_partial_apply_shows_the_same_commit_as_current_and_previous() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    cache_entry(&dirs, "bbbb", Some("1764590460"));
    std::fs::write(
        dirs.state_file(),
        r#"{"commit":"bbbb","previous":"bbbb","agents":{"claude":{"mcps":{"github":{"hash":"h"}}}}}"#,
    )
    .unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.current, view.previous);
    assert_eq!(
        view.previous.unwrap().committed_at.as_deref(),
        Some("2025-12-01T12:01:00Z")
    );
    assert_eq!((view.items, view.agents), (1, 1));
}

#[test]
fn a_first_partial_apply_has_items_but_no_commit() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    std::fs::write(
        dirs.state_file(),
        r#"{"agents":{"claude":{"mcps":{"a":{"hash":"h"},"b":{"hash":"h"}},"plugins":{"p":{"hash":"h"}}}}}"#,
    )
    .unwrap();
    let view = load(&dirs).unwrap();
    assert!(view.configured);
    assert_eq!((view.current, view.previous), (None, None));
    assert_eq!((view.items, view.agents), (3, 1));
}

#[test]
fn configured_without_a_state_json_has_nothing_applied() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    configure(&dirs);
    let view = load(&dirs).unwrap();
    assert!(view.configured);
    assert_eq!((view.current, view.previous), (None, None));
    assert_eq!((view.items, view.agents), (0, 0));
}

#[test]
fn an_invalid_machine_toml_is_an_error_naming_it() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::write(dirs.machine_file(), "isto = [").unwrap();
    let error = format!("{:#}", load(&dirs).unwrap_err());
    assert!(error.contains("machine.toml"), "{error}");
}

#[test]
fn only_the_rotated_check_log_is_still_read() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let log = checklog::path(&dirs);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(
        log.with_extension("log.1"),
        "2026-11-30T09:00:00Z sem novidade em abc\n2026-11-30T09:10:00Z erro: x\n",
    )
    .unwrap();
    assert!(!log.exists());
    let view = load(&dirs).unwrap();
    let texts: Vec<&str> = view.checks.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, vec!["erro: x", "sem novidade em abc"]);
}

#[test]
fn the_limit_of_check_lines_counts_both_files() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    let log = checklog::path(&dirs);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let lines = |tag: &str, n: usize| -> String {
        (0..n)
            .map(|i| format!("2026-12-01T10:{i:02}:00Z sem novidade em {tag}\n"))
            .collect()
    };
    std::fs::write(&log, lines("novo", 12)).unwrap();
    std::fs::write(log.with_extension("log.1"), lines("velho", 12)).unwrap();
    let view = load(&dirs).unwrap();
    assert_eq!(view.checks.len(), MAX_CHECKS);
    let velho = view
        .checks
        .iter()
        .filter(|c| c.text.ends_with("velho"))
        .count();
    assert_eq!(velho, MAX_CHECKS - 12);
    assert!(view.checks[..12].iter().all(|c| c.text.ends_with("novo")));
}

#[test]
fn a_check_line_is_split_into_its_time_and_text() {
    let bare = check_line("2026-12-01T10:00:00Z");
    assert_eq!(bare.at, None);
    assert_eq!(bare.level, CheckLevel::Info);
    let spaced = check_line("2026-12-01T10:00:00Z    erro: x   ");
    assert_eq!(spaced.at.as_deref(), Some("2026-12-01T10:00:00Z"));
    assert_eq!(spaced.text, "erro: x");
    assert_eq!(check_line("2026-12-01 10:00:00 erro: x").at, None);
}

#[test]
fn every_text_the_check_writes_has_its_level() {
    use CheckLevel::*;
    let cases = [
        ("sem novidade em 8d41e07", Info),
        ("nada aplicável em 8d41e07", Info),
        ("agsync 0.18.0 é a última versão", Info),
        ("agsync 0.19.0 disponível (já avisado)", Info),
        ("remoto inacessível, nada mudou: fatal: x", Error),
        ("snapshot de 8d41e07 falhou, nada mudou: x", Error),
        ("erro: ler machine.toml: x", Error),
        (
            "aviso: gravar C:\\x\\last-check falhou: acesso negado",
            Error,
        ),
        ("versão nova do agsync: consulta falhou: x", Error),
        (
            "agsync: 1 mudança pendente (8d41e07); rode `agsync apply` (notificado)",
            Pending,
        ),
        (
            "agsync: 1 mudança pendente (8d41e07); rode `agsync apply` (já avisado)",
            Pending,
        ),
        (
            "agsync: 2 instalações manuais com o mesmo nome no agsync.yaml (8d41e07); `agsync apply --adopt` substitui (notificado)",
            Pending,
        ),
        (
            "agsync: 3 mudanças pendentes e 1 instalação manual com o mesmo nome no agsync.yaml (8d41e07); rode `agsync apply` (`--adopt` substitui as manuais) (notificado)",
            Pending,
        ),
        (
            "agsync: agsync.yaml inválido no commit 8d41e07; veja `agsync status` (notificado)",
            Error,
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(check_line(text).level, expected, "{text}");
    }
}

#[test]
fn a_backup_name_that_exists_only_outside_the_backups_folder_is_refused() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups()).unwrap();
    std::fs::write(dirs.data.join("state.json"), "").unwrap();
    std::fs::write(dirs.config.join("machine.toml"), "").unwrap();
    for name in ["state.json", "machine.toml", "backups"] {
        let error = format!("{:#}", backup_path(&dirs, name).unwrap_err());
        assert!(error.contains("não existe mais"), "{name}: {error}");
    }
}

#[test]
fn a_backup_folder_is_found_by_its_name_too() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups().join("skill-review-1764590400000")).unwrap();
    assert!(
        backup_path(&dirs, "skill-review-1764590400000")
            .unwrap()
            .is_dir()
    );
}

#[test]
fn a_backup_name_with_a_stream_or_a_root_is_refused() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups()).unwrap();
    for bad in ["claude.json:stream", "/abs", "\\\\srv\\share"] {
        assert!(backup_path(&dirs, bad).is_err(), "{bad:?}");
    }
}

#[test]
fn backup_labels_without_a_known_agent_have_no_agent() {
    let tmp = TempDir::new("agsync-history").unwrap();
    let dirs = dirs(&tmp);
    std::fs::create_dir_all(dirs.backups().join("cache-review-1764590400000")).unwrap();
    std::fs::create_dir_all(dirs.backups().join("outra-pasta-1764590300000")).unwrap();
    for name in [
        "opencode.jsonc.1764590200000",
        "hermes-config.yaml.1764590100000",
        "antigravity-mcp_config.json.1764590000000",
        "desconhecido.txt.1764589900000",
    ] {
        std::fs::write(dirs.backups().join(name), "").unwrap();
    }
    let view = load(&dirs).unwrap();
    let rows: Vec<(&str, Option<&str>)> = view
        .backups
        .iter()
        .map(|b| (b.file.as_str(), b.agent.as_deref()))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("cache da skill review", None),
            ("outra-pasta", None),
            ("opencode.jsonc", Some("opencode")),
            ("hermes-config.yaml", Some("hermes")),
            ("antigravity-mcp_config.json", Some("antigravity")),
            ("desconhecido.txt", None),
        ]
    );
}

#[test]
fn lines_written_before_the_accents_keep_their_level() {
    assert_eq!(
        level("agsync: agsync.yaml invalido no commit 8d41e07; veja `agsync status`"),
        CheckLevel::Error
    );
    assert_eq!(
        level("remoto inacessivel, nada mudou: fatal: x"),
        CheckLevel::Error
    );
}

#[test]
fn a_pending_line_whose_notification_failed_is_still_pending() {
    assert_eq!(
        level(
            "agsync: 1 mudança pendente (8d41e07); rode `agsync apply` (notificação não mostrada: notify-send falhou (exit 1))"
        ),
        CheckLevel::Pending
    );
    assert_eq!(
        level("agsync: agsync.yaml inválido no commit 8d41e07; veja `agsync status`"),
        CheckLevel::Error
    );
}
