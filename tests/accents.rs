use std::path::{Path, PathBuf};

const WORDS: &[&str] = &[
    "nao",
    "ja",
    "so",
    "esta",
    "estao",
    "ate",
    "ha",
    "voce",
    "tambem",
    "apos",
    "sao",
    "serao",
    "sera",
    "entao",
    "mao",
    "maquina",
    "binario",
    "binarios",
    "codigo",
    "usuario",
    "usuarios",
    "historico",
    "proximo",
    "ultima",
    "ultimo",
    "numero",
    "numeros",
    "propria",
    "proprio",
    "valido",
    "invalido",
    "invalida",
    "referencia",
    "comeca",
    "comecar",
    "mudanca",
    "mudancas",
    "nivel",
    "transitorio",
    "temporaria",
    "simbolico",
    "copias",
    "espacos",
    "espaco",
    "virgula",
    "virgulas",
    "grafica",
    "servico",
];

const SUFFIXES: &[&str] = &[
    "cao", "coes", "sao", "soes", "avel", "ivel", "aveis", "iveis",
];

const KEPT: &[(&str, &str)] = &[
    ("agent/link.rs", "ilegivel"),
    ("history.rs", "agsync.yaml invalido"),
    ("history.rs", "remoto inacessivel"),
];

fn kept_in(file: &Path) -> Vec<&'static str> {
    KEPT.iter()
        .filter(|(place, _)| file.ends_with(place))
        .map(|(_, phrase)| *phrase)
        .collect()
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("tests.rs") {
            found.push(path);
        }
    }
}

fn without_tests(text: &str) -> &str {
    match text.find("#[cfg(test)]\nmod tests") {
        Some(end) => &text[..end],
        None => text,
    }
}

fn raw_literal(text: &str, start: usize) -> Option<(usize, usize, usize)> {
    let rest = &text[start..];
    let after_r = rest.strip_prefix("br").or_else(|| rest.strip_prefix('r'))?;
    let hashes = after_r.len() - after_r.trim_start_matches('#').len();
    let body = after_r[hashes..].strip_prefix('"')?;
    let open = rest.len() - body.len();
    let close = format!("\"{}", "#".repeat(hashes));
    let len = body.find(&close)?;
    Some((
        start + open,
        start + open + len,
        start + open + len + close.len(),
    ))
}

fn literals(text: &str) -> Vec<(usize, String)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let prev_is_ident = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if text[i..].starts_with("//") {
            i = text[i..].find('\n').map_or(bytes.len(), |n| i + n);
        } else if bytes[i] == b'\'' {
            i += char_literal_len(&text[i..]);
        } else if let Some((start, end, next)) = raw_literal(text, i).filter(|_| !prev_is_ident) {
            found.push((line_of(text, i), text[start..end].to_string()));
            i = next;
        } else if bytes[i] == b'"' {
            let end = string_end(bytes, i + 1);
            found.push((line_of(text, i), text[i + 1..end].to_string()));
            i = end + 1;
        } else {
            i += 1;
        }
    }
    found
}

fn char_literal_len(rest: &str) -> usize {
    let mut chars = rest.char_indices().skip(1);
    match chars.next() {
        Some((_, '\\')) => rest[2..].find('\'').map_or(1, |n| n + 3),
        Some((_, c)) if rest[1 + c.len_utf8()..].starts_with('\'') => 2 + c.len_utf8(),
        _ => 1,
    }
}

fn string_end(bytes: &[u8], mut j: usize) -> usize {
    while j < bytes.len() && bytes[j] != b'"' {
        j += if bytes[j] == b'\\' { 2 } else { 1 };
    }
    j
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

fn unaccented(literal: &str, kept: &[&str]) -> Vec<String> {
    let literal = kept
        .iter()
        .fold(literal.to_string(), |text, kept| text.replace(kept, " "));
    let literal = literal.as_str();
    let bytes = literal.as_bytes();
    let mut found = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        if !bytes[start].is_ascii_alphabetic() {
            start += 1;
            continue;
        }
        let mut end = start;
        while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
            end += 1;
        }
        if is_word(bytes, start, end) && lacks_accent(&literal[start..end]) {
            found.push(literal[start..end].to_string());
        }
        start = end;
    }
    found
}

fn is_word(bytes: &[u8], start: usize, end: usize) -> bool {
    let glued = |b: u8| !b.is_ascii() || b"-/_.#=".contains(&b);
    let before = start > 0 && glued(bytes[start - 1]);
    let after = end < bytes.len() && glued(bytes[end]);
    !before && !after
}

fn lacks_accent(word: &str) -> bool {
    let word = word.to_lowercase();
    WORDS.contains(&word.as_str()) || SUFFIXES.iter().any(|s| word.ends_with(s))
}

#[test]
fn user_messages_in_core_and_cli_keep_their_accents() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    sources(&root.join("crates/agsync-core/src"), &mut files);
    let mut offenders = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap().replace("\r\n", "\n");
        let kept = kept_in(file);
        for (line, literal) in literals(without_tests(&text)) {
            for word in unaccented(&literal, &kept) {
                let place = file.strip_prefix(root).unwrap().display();
                offenders.push(format!("{place}:{line}: {word}"));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "palavras sem acento em strings:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn the_check_flags_unaccented_words_and_keeps_identifiers() {
    assert_eq!(
        unaccented("ref nao encontrada; versao nova", &[]),
        ["nao", "versao"]
    );
    assert_eq!(
        unaccented("1 instalacao e 2 mudancas", &[]),
        ["instalacao", "mudancas"]
    );
    assert_eq!(
        unaccented("Mudanças só valem após reiniciar", &[]),
        Vec::<String>::new()
    );
    assert_eq!(
        unaccented("docs/solucao-de-problemas.html", &[]),
        Vec::<String>::new()
    );
    assert_eq!(unaccented("so-do-arquivo-cl1", &[]), Vec::<String>::new());
    assert_eq!(unaccented("remoto inacessivel", &[]), ["inacessivel"]);
}

#[test]
fn literals_are_read_past_comments_chars_and_raw_strings() {
    let code = "// nao\nlet c = '\"'; let l: &'a str = r#\"versao \"x\"\"#; f(\"ja\\\" e\");";
    let texts: Vec<String> = literals(code).into_iter().map(|(_, t)| t).collect();
    assert_eq!(texts, ["versao \"x\"", "ja\\\" e"]);
}

#[test]
fn the_allowlist_keeps_only_its_own_words_and_only_where_it_is_matched() {
    let kept = kept_in(Path::new("crates/agsync-core/src/history.rs"));
    assert!(kept_in(Path::new("crates/agsync-core/src/check.rs")).is_empty());
    assert_eq!(
        unaccented("agsync.yaml invalido no commit", &kept),
        Vec::<String>::new()
    );
    assert_eq!(unaccented("arquivo ilegivel", &kept), ["ilegivel"]);
    assert_eq!(unaccented("remoto inacessivel; nao mudou", &kept), ["nao"]);
    assert_eq!(
        unaccented("agsync.yaml invalido", &kept),
        Vec::<String>::new()
    );
    assert_eq!(unaccented("config invalido", &kept), ["invalido"]);
}

#[test]
fn words_are_matched_whole_ignoring_case_and_accented_forms() {
    assert_eq!(unaccented("Nao e VOCE", &[]), ["Nao", "VOCE"]);
    assert_eq!(unaccented("nãos naos sozinho", &[]), Vec::<String>::new());
    assert_eq!(unaccented("só não já até", &[]), Vec::<String>::new());
    assert_eq!(unaccented("`nao`", &[]), ["nao"]);
    assert_eq!(unaccented("--nao-ja=so", &[]), Vec::<String>::new());
    assert_eq!(unaccented("a.nao", &[]), Vec::<String>::new());
    assert_eq!(unaccented("config_nao", &[]), Vec::<String>::new());
}

#[test]
fn the_scanner_skips_test_modules_and_reports_the_line() {
    let text = "fn a() {}\nlet s = \"nao\";\n#[cfg(test)]\nmod tests {\n    \"ja\"\n}\n";
    let kept = without_tests(text);
    assert!(!kept.contains("\"ja\""));
    let found = literals(kept);
    assert_eq!(found, [(2, "nao".to_string())]);
}
