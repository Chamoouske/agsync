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
