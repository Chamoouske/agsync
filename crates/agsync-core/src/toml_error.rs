//! A TOML file that does not parse, for the user. The error of the `toml` crates shows the line,
//! which may hold a secret, or be of a file only `sudo` can read: only its position is kept.

use std::ops::Range;
use std::path::Path;

/// `<file> inválido: linha L, coluna C: <reason>`. The `reason` must not quote `text`: that of
/// a syntax error does not, that of a value of the wrong type does.
pub(crate) fn invalid(
    file: &Path,
    text: &str,
    span: Option<Range<usize>>,
    reason: &str,
) -> anyhow::Error {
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
        let text = "a = 1\r\nção = ?";
        let at = text.find('?').unwrap();
        let error = |span| invalid(Path::new("f.toml"), text, span, "r").to_string();
        assert_eq!(
            error(Some(at..at + 1)),
            "f.toml inválido: linha 2, coluna 7: r"
        );
        assert_eq!(
            error(Some(999..999)),
            "f.toml inválido: linha 2, coluna 8: r"
        );
        assert_eq!(error(None), "f.toml inválido: r");
    }
}
