use agsync_core::tmp::TempDir;

use super::*;

const SECRET: &str = "s3cr3t-valor-do-token-123";

fn s(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

/// Folders of a machine whose `secrets.env` holds `secrets.env` text.
fn machine(secrets_env: &str) -> (TempDir, Dirs) {
    let tmp = TempDir::new("agsync-applog").unwrap();
    let dirs = Dirs {
        config: tmp.path().join("config"),
        data: tmp.path().join("data"),
    };
    std::fs::create_dir_all(&dirs.config).unwrap();
    std::fs::write(secret::file_path(&dirs.config), secrets_env).unwrap();
    (tmp, dirs)
}

fn read_log(dirs: &Dirs) -> String {
    std::fs::read_to_string(path(dirs)).unwrap()
}

#[test]
fn every_occurrence_of_a_secret_is_masked() {
    let out = clean(
        &format!("falhou com {SECRET} e de novo {SECRET}"),
        &s(&[SECRET]),
    );
    assert_eq!(out, "falhou com *** e de novo ***");
}

#[test]
fn a_secret_that_contains_another_is_not_left_in_pieces() {
    let out = clean("token abcdef-fim", &s(&["abc", "abcdef-fim"]));
    assert_eq!(out, "token ***");
}

#[test]
fn an_empty_secret_masks_nothing() {
    assert_eq!(clean("texto", &s(&[""])), "texto");
}

#[test]
fn line_breaks_are_escaped_so_one_event_is_one_line() {
    let out = clean("a\nb\r\nc\rd", &[]);
    assert_eq!(out, "a\\nb\\nc\\nd");
    assert!(!out.contains('\n') && !out.contains('\r'));
}

#[test]
fn a_secret_at_the_cut_is_masked_before_cutting_not_left_in_half() {
    let text = format!("{}{SECRET}{}", "x".repeat(MAX_LINE - 10), "y".repeat(100));
    let out = clean(&text, &s(&[SECRET]));
    assert!(out.ends_with("…[cortado]"), "{out}");
    for len in 4..=SECRET.len() {
        assert!(
            !out.contains(&SECRET[..len]),
            "sobrou um pedaço do segredo: {}",
            &SECRET[..len]
        );
    }
}

#[test]
fn a_short_line_is_not_cut() {
    assert_eq!(clean("curta", &[]), "curta");
}

#[test]
fn the_window_failure_names_its_source_without_surprises() {
    assert_eq!(window_failure("erro", "boom", None), "janela (erro): boom");
    assert_eq!(
        window_failure("erro", "boom", Some("at x (y.js:1)")),
        "janela (erro): boom | at x (y.js:1)"
    );
    assert_eq!(
        window_failure("a b/c\n", "m", Some("  ")),
        "janela (abc): m"
    );
    assert_eq!(window_failure("???", "m", None), "janela (janela): m");
}

#[test]
fn the_log_lives_next_to_check_log() {
    let (_tmp, dirs) = machine("");
    assert_eq!(path(&dirs), dirs.logs().join("app.log"));
    assert_eq!(checklog::path(&dirs).parent(), path(&dirs).parent());
}

#[test]
fn a_line_has_time_level_and_text() {
    let (_tmp, dirs) = machine("");
    write(&dirs, Level::Error, "status: git ls-remote falhou");
    let log = read_log(&dirs);
    let (time, rest) = log.split_once(' ').unwrap();
    assert_eq!(time.len(), 20, "{time}");
    assert!(time.ends_with('Z'), "{time}");
    assert_eq!(rest, "ERRO status: git ls-remote falhou\n");
}

#[test]
fn the_log_never_holds_a_value_of_secrets_env() {
    let (_tmp, dirs) = machine(&format!(
        "# comentário\nAPI_TOKEN={SECRET}\nOUTRO=valor-secreto-2\n"
    ));
    write(
        &dirs,
        Level::Error,
        &format!("apply: header Authorization: Bearer {SECRET}"),
    );
    write(
        &dirs,
        Level::Error,
        &window_failure(
            "error",
            &format!("falha com {SECRET}"),
            Some("at x\nvalor-secreto-2"),
        ),
    );
    write(&dirs, Level::Info, "valor-secreto-2");
    let log = read_log(&dirs);
    assert!(!log.contains(SECRET), "{log}");
    assert!(!log.contains("valor-secreto-2"), "{log}");
    assert_eq!(log.matches("***").count(), 4, "{log}");
}

#[test]
fn the_environment_value_of_a_secrets_env_name_is_masked_too() {
    // The environment wins over the file when agsync resolves a name, so the secret in use
    // may be the one that is only in the environment.
    let name = format!("AGSYNC_TEST_APPLOG_{}", std::process::id());
    let (_tmp, dirs) = machine(&format!("{name}=valor-do-arquivo\n"));
    // SAFETY: the name is unique to this test, which is its only reader and writer.
    unsafe { std::env::set_var(&name, "valor-do-ambiente-xyz") };
    write(
        &dirs,
        Level::Error,
        "erro: valor-do-ambiente-xyz e valor-do-arquivo",
    );
    unsafe { std::env::remove_var(&name) };
    let log = read_log(&dirs);
    assert!(!log.contains("valor-do-ambiente-xyz"), "{log}");
    assert!(!log.contains("valor-do-arquivo"), "{log}");
}

#[test]
fn a_missing_secrets_file_is_no_secrets() {
    let tmp = TempDir::new("agsync-applog").unwrap();
    let dirs = Dirs {
        config: tmp.path().join("sem-config"),
        data: tmp.path().join("data"),
    };
    write(&dirs, Level::Info, "iniciado");
    assert!(read_log(&dirs).ends_with(" INFO iniciado\n"));
}

#[test]
fn past_one_megabyte_the_log_is_renamed_to_dot_one() {
    let (_tmp, dirs) = machine("");
    let line = "x".repeat(2000);
    for _ in 0..600 {
        write(&dirs, Level::Info, &line);
    }
    let old = path(&dirs).with_extension("log.1");
    assert!(old.is_file(), "faltou app.log.1");
    let size = |p: &std::path::Path| std::fs::metadata(p).unwrap().len();
    assert!(size(&old) <= MAX_BYTES && size(&path(&dirs)) <= MAX_BYTES);
}

/// Resolves a name the way a plan does, so the core remembers the value.
fn resolve(name: &str, value: &str) {
    // SAFETY: the name is unique to the test that calls this, its only reader and writer.
    unsafe { std::env::set_var(name, value) };
    let found = secret::Secrets::default().lookup(name);
    unsafe { std::env::remove_var(name) };
    assert_eq!(found.map(|(_, v)| v).as_deref(), Some(value));
}

#[test]
fn a_secret_that_only_exists_in_the_environment_is_masked_once_the_core_used_it() {
    // Not in secrets.env at all: the manifest says ${GITHUB_TOKEN} and the shell has it.
    let (_tmp, dirs) = machine("");
    resolve(
        &format!("AGSYNC_TEST_APPLOG_ONLYENV_{}", std::process::id()),
        "ghp_so-do-ambiente-4242",
    );
    write(
        &dirs,
        Level::Error,
        "claude mcp add --env TOKEN=ghp_so-do-ambiente-4242 falhou",
    );
    let log = read_log(&dirs);
    assert!(!log.contains("ghp_so-do-ambiente-4242"), "{log}");
    assert!(log.contains("--env TOKEN=*** falhou"), "{log}");
}

#[test]
fn a_secret_of_secrets_env_that_the_core_resolved_is_masked_under_any_name() {
    let (_tmp, dirs) = machine("");
    let file = std::collections::BTreeMap::from([(
        "QUALQUER_NOME".to_string(),
        "valor-do-arquivo-8123".to_string(),
    )]);
    let _ = secret::Secrets::from_file_values(file).lookup("QUALQUER_NOME");
    write(
        &dirs,
        Level::Error,
        "header Authorization: valor-do-arquivo-8123",
    );
    assert!(!read_log(&dirs).contains("valor-do-arquivo-8123"));
}

#[test]
fn a_value_of_one_or_two_characters_is_no_secret_and_is_left_alone() {
    let (_tmp, dirs) = machine("");
    resolve(
        &format!("AGSYNC_TEST_APPLOG_SHORT_{}", std::process::id()),
        "ab",
    );
    write(&dirs, Level::Info, "abc ab cab");
    assert!(read_log(&dirs).ends_with(" INFO abc ab cab\n"));
}

#[test]
fn the_user_and_token_of_a_url_are_masked() {
    let cases = [
        (
            "https://user:tok3n@github.com/org/repo.git",
            "https://***@github.com/org/repo.git",
        ),
        (
            "https://ghp_abc123@github.com/org/repo.git",
            "https://***@github.com/org/repo.git",
        ),
        (
            "fatal: unable to access 'https://u:p@h.io:8443/x/': 403",
            "fatal: unable to access 'https://***@h.io:8443/x/': 403",
        ),
        (
            "a https://u1:p1@h1/x e https://u2:p2@h2/y",
            "a https://***@h1/x e https://***@h2/y",
        ),
        (
            "ssh://git@github.com/org/repo.git",
            "ssh://git@github.com/org/repo.git",
        ),
        ("git@github.com:org/repo.git", "git@github.com:org/repo.git"),
        ("https://host/p?email=a@b.c", "https://host/p?email=a@b.c"),
        ("a://b@c d@e", "a://***@c d@e"),
        ("sem url nenhuma", "sem url nenhuma"),
    ];
    for (input, expected) in cases {
        assert_eq!(clean(input, &[]), expected, "{input}");
    }
}

#[test]
fn a_git_error_that_quotes_the_repo_url_does_not_leak_its_credential() {
    let (_tmp, dirs) = machine("");
    write(
        &dirs,
        Level::Error,
        "status: git ls-remote falhou: fatal: unable to access 'https://dono:ghp_segredo999@github.com/org/repo.git/'",
    );
    let log = read_log(&dirs);
    assert!(
        !log.contains("ghp_segredo999") && !log.contains("dono:"),
        "{log}"
    );
    assert!(
        log.contains("'https://***@github.com/org/repo.git/'"),
        "{log}"
    );
}

fn failed_apply(secret: &str) -> Applied {
    Applied {
        plan: agsync_core::report::DiffView {
            agents: Vec::new(),
            builds: Vec::new(),
            warnings: Vec::new(),
        },
        skipped: vec!["antigravity: agy nao encontrado no PATH".into()],
        imported_build: false,
        pending: true,
        confirmed: true,
        events: vec![
            Event::BuildStarted {
                name: "linear".into(),
                sha: "a1b2c3d".into(),
            },
            Event::BuildFailed {
                name: "linear".into(),
                error: format!("npm ci falhou; TOKEN={secret}"),
            },
            Event::BackupFailed {
                agent: "claude",
                error: format!("copiar: {secret}"),
            },
            Event::ItemFailed {
                agent: "codex",
                kind: "mcp",
                name: "github".into(),
                error: format!("codex mcp add --env TOKEN={secret}"),
            },
            Event::StateSaveFailed {
                error: format!("gravar: {secret}"),
            },
            Event::Written {
                agent: "claude",
                kind: "skill",
                name: "review".into(),
                action: agsync_core::plan::Action::Add,
            },
        ],
        failures: 4,
        mcp_written: false,
        hints: Vec::new(),
    }
}

#[test]
fn an_apply_logs_its_totals_and_every_failure_without_the_secret() {
    let (_tmp, dirs) = machine("");
    resolve(
        &format!("AGSYNC_TEST_APPLOG_APPLY_{}", std::process::id()),
        "valor-do-apply-5566",
    );
    let lines = apply_lines(&failed_apply("valor-do-apply-5566"));
    assert_eq!(
        lines.len(),
        5,
        "o total e as 4 falhas; o que deu certo não entra: {lines:?}"
    );
    assert_eq!(
        lines[0],
        (
            Level::Error,
            "apply: terminou (1 aplicados, 1 pulados, 4 falhas)".to_string()
        )
    );
    for (level, line) in &lines {
        write(&dirs, *level, line);
    }
    let log = read_log(&dirs);
    assert!(!log.contains("valor-do-apply-5566"), "{log}");
    assert_eq!(log.matches("***").count(), 4, "{log}");
    assert!(
        log.contains("apply: build do mcp linear falhou: npm ci falhou; TOKEN=***"),
        "{log}"
    );
}

#[test]
fn a_clean_apply_is_one_info_line() {
    let mut applied = failed_apply("x");
    applied
        .events
        .retain(|e| matches!(e, Event::Written { .. }));
    applied.failures = 0;
    assert_eq!(
        apply_lines(&applied),
        [(
            Level::Info,
            "apply: terminou (1 aplicados, 1 pulados, 0 falhas)".to_string()
        )]
    );
}

#[test]
fn the_window_gets_twenty_logged_failures_a_minute_then_a_count() {
    let mut limiter = Limiter::new(Duration::from_secs(60), 20);
    let t0 = Instant::now();
    for i in 0..20 {
        assert_eq!(
            limiter.admit(t0 + Duration::from_secs(i)),
            Admit::Log { dropped: 0 },
            "#{i}"
        );
    }
    for i in 20..25 {
        assert_eq!(
            limiter.admit(t0 + Duration::from_secs(i)),
            Admit::Drop,
            "#{i}"
        );
    }
    // The next minute opens, and says how many were left out.
    assert_eq!(
        limiter.admit(t0 + Duration::from_secs(61)),
        Admit::Log { dropped: 5 }
    );
    assert_eq!(
        limiter.admit(t0 + Duration::from_secs(62)),
        Admit::Log { dropped: 0 }
    );
}
