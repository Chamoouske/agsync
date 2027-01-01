//! A TOML file that does not parse, for the user. The error of the `toml` crates shows the line,
//! which may hold a secret, or be of a file only `sudo` can read: only its position is kept.

use std::ops::Range;
use std::path::Path;

/// `<file> inválido: linha L, coluna C: <reason>`. The reason of a `text` that `toml_edit` refuses
/// is its own, which quotes nothing, also for a number too long for any type. A `text` it accepts
/// failed on what a value is, whose reason would quote it: `span` and `otherwise` are used, and
/// `otherwise` must not quote `text`.
pub(crate) fn invalid(
    file: &Path,
    text: &str,
    span: Option<Range<usize>>,
    otherwise: &str,
) -> anyhow::Error {
    let (span, reason) = match text.parse::<toml_edit::DocumentMut>() {
        Err(e) => (e.span(), e.message().to_string()),
        Ok(_) => (span, otherwise.to_string()),
    };
    let at = span.map_or(String::new(), |span| {
        let bytes = text.as_bytes();
        let before = bytes.get(..span.start).unwrap_or(bytes);
        let line = before.iter().filter(|&&b| b == b'\n').count() + 1;
        let last = before.rsplit(|&b| b == b'\n').next().unwrap_or_default();
        let column = String::from_utf8_lossy(last).chars().count() + 1;
        format!("linha {line}, coluna {column}: ")
    });
    anyhow::anyhow!("{} inválido: {at}{reason}", file.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_counts_lines_and_characters() {
        let text = "a = 1\r\nb = \"ç\" # ?";
        let at = text.find('?').unwrap();
        let error = |span| invalid(Path::new("f.toml"), text, span, "r").to_string();
        assert_eq!(
            error(Some(at..at + 1)),
            "f.toml inválido: linha 2, coluna 11: r"
        );
        assert_eq!(
            error(Some(999..999)),
            "f.toml inválido: linha 2, coluna 12: r"
        );
        assert_eq!(error(None), "f.toml inválido: r");
    }

    #[test]
    fn the_reason_of_a_text_that_does_not_parse_quotes_nothing() {
        let text = "a = 73517351735173517351735";
        let error = invalid(Path::new("f.toml"), text, None, "r").to_string();
        assert_eq!(
            error,
            "f.toml inválido: linha 1, coluna 5: integer number overflowed"
        );
    }
}
