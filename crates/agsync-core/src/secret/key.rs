//! This machine's HMAC key for secret prints: what the state keeps instead of a value.

use std::path::{Path, PathBuf};

use anyhow::Context;
use sha2::{Digest, Sha256};

const LEN: usize = 32;
const BLOCK: usize = 64;

/// Random key, created once per machine and kept next to `secrets.env`, with the same
/// file protection. Never in the state.
pub struct Key([u8; LEN]);

impl Key {
    /// The key, `None` when the file is missing or its content is broken. Any other read
    /// error is returned, so a file locked for a moment never gets replaced.
    pub fn read(config_dir: &Path) -> anyhow::Result<Option<Key>> {
        let file = path(config_dir);
        let text = match crate::regular::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).with_context(|| format!("ler {}", file.display())),
        };
        Ok(from_hex(text.trim()).map(Key))
    }

    /// [`Key::read`] for who goes on without a key it cannot use, but not past a file that is
    /// no file.
    pub fn read_if_usable(config_dir: &Path) -> anyhow::Result<Option<Key>> {
        crate::regular::check(&path(config_dir))?;
        Ok(Key::read(config_dir).ok().flatten())
    }

    /// The key, created on first use or when the file is gone or broken.
    pub fn load_or_create(config_dir: &Path) -> anyhow::Result<Key> {
        if let Some(key) = Key::read(config_dir)? {
            return Ok(key);
        }
        let mut bytes = [0u8; LEN];
        getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("gerar chave: {e}"))?;
        let file = path(config_dir);
        super::file::write_private(&file, hex(&bytes).as_bytes())
            .with_context(|| format!("gravar {}", file.display()))?;
        Ok(Key(bytes))
    }

    /// Print of secret `name` holding `value`.
    pub fn secret(&self, name: &str, value: &str) -> String {
        self.print(&format!("{name}={value}"))
    }

    /// Print of the hash of an entry as written to the agent, secret values included.
    pub fn written(&self, hash: &str) -> String {
        self.print(&format!(":written={hash}"))
    }

    fn print(&self, text: &str) -> String {
        hex(&hmac_sha256(&self.0, text.as_bytes()))
    }
}

/// `secrets.key` inside the local config dir.
pub fn path(config_dir: &Path) -> PathBuf {
    config_dir.join("secrets.key")
}

/// HMAC-SHA256 (RFC 2104) of `msg` under a key shorter than a block.
fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut block = [0u8; BLOCK];
    for (slot, byte) in block.iter_mut().zip(key) {
        *slot = *byte;
    }
    let pad = |byte: u8| block.map(|b| b ^ byte);
    let inner = Sha256::new()
        .chain_update(pad(0x36))
        .chain_update(msg)
        .finalize();
    Sha256::new()
        .chain_update(pad(0x5c))
        .chain_update(inner)
        .finalize()
        .into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(text: &str) -> Option<[u8; LEN]> {
    if text.len() != LEN * 2 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; LEN];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmp::TempDir;

    #[test]
    fn hmac_matches_rfc_4231_case_2() {
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn key_is_created_once_private_and_reused() {
        let tmp = TempDir::new("agsync-test").unwrap();
        assert!(Key::read(tmp.path()).unwrap().is_none());
        let first = Key::load_or_create(tmp.path()).unwrap();
        let again = Key::load_or_create(tmp.path()).unwrap();
        assert_eq!(first.secret("A", "v"), again.secret("A", "v"));
        assert!(super::super::file::is_private(&path(tmp.path())).unwrap());
    }

    #[test]
    fn prints_differ_by_key_name_and_value_and_never_hold_the_value() {
        let a = Key([1; LEN]);
        let b = Key([2; LEN]);
        let print = a.secret("DB", "senha-antiga");
        assert_ne!(print, b.secret("DB", "senha-antiga"));
        assert_ne!(print, a.secret("DB", "senha-nova"));
        assert_ne!(print, a.secret("OTHER", "senha-antiga"));
        assert_ne!(print, crate::hash::hash_bytes(b"senha-antiga"));
        assert!(!print.contains("senha"));
        assert_ne!(a.written("h"), a.secret("", "h"));
    }

    #[test]
    fn a_broken_key_file_is_replaced() {
        let tmp = TempDir::new("agsync-test").unwrap();
        std::fs::write(path(tmp.path()), "nao-e-hex").unwrap();
        assert!(Key::read(tmp.path()).unwrap().is_none());
        Key::load_or_create(tmp.path()).unwrap();
        assert!(Key::read(tmp.path()).unwrap().is_some());
    }
}
