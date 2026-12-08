#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-mint-encryption-tool: LUKS disk-encryption management.
//!
//! Real implementation over `cryptsetup`: LUKS header probing
//! (`isLuks`), `luksFormat`/`luksOpen`/`luksClose`/`status`, and parsing
//! of `luksDump` output into typed header/keyslot/token/digest info.
//! Inspired by Linux Mint's mintencrypt/mintstick tools.
//!
//! Binary is `SIGMAOS_CRYPTSETUP` or `cryptsetup`.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Parsed `cryptsetup luksDump` header information.
#[derive(Debug, Clone, PartialEq)]
pub struct LuksHeader {
    /// LUKS version (1 or 2).
    pub version: u32,
    /// Header UUID.
    pub uuid: String,
    /// Cipher spec, e.g. `aes-xts-plain64`.
    pub cipher: Option<String>,
    /// Cipher mode, e.g. `xts-plain64`.
    pub cipher_mode: Option<String>,
    /// Hash spec, e.g. `sha256`.
    pub hash: Option<String>,
    /// Key slots present (indices).
    pub keyslots: Vec<u32>,
    /// Tokens area entries.
    pub tokens: Vec<String>,
    /// Digest algorithms in use.
    pub digests: Vec<String>,
}

fn cryptsetup_bin() -> String {
    std::env::var("SIGMAOS_CRYPTSETUP")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "cryptsetup".to_string())
}

fn run(args: &[&str]) -> io::Result<std::process::Output> {
    Command::new(cryptsetup_bin())
        .args(args)
        .stdin(Stdio::null())
        .output()
}

/// Does `path` contain a LUKS header? (`cryptsetup isLuks`)
pub fn is_luks(path: &Path) -> bool {
    run(&["isLuks", &path.display().to_string()])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Parse `cryptsetup luksDump` text output.
pub fn parse_luks_dump(text: &str) -> Option<LuksHeader> {
    let mut h = LuksHeader {
        version: 0,
        uuid: String::new(),
        cipher: None,
        cipher_mode: None,
        hash: None,
        keyslots: Vec::new(),
        tokens: Vec::new(),
        digests: Vec::new(),
    };
    let mut section = "";
    for line in text.lines() {
        let line = line.trim_end();
        if line.starts_with("Keyslots:") {
            section = "keyslots";
            continue;
        }
        if line.starts_with("Tokens:") {
            section = "tokens";
            continue;
        }
        if line.starts_with("Digests:") {
            section = "digests";
            continue;
        }
        if line.starts_with("Segments:") || line.starts_with("Flags:") {
            section = "";
            continue;
        }
        // Section entries like "  0: luks2" or "  0: pbkdf2" — numeric
        // key, handled before generic Key:value fields.
        if let Some((idx, val)) = line.split_once(':') {
            if idx.trim().chars().all(|c| c.is_ascii_digit()) && !idx.trim().is_empty() {
                match section {
                    "keyslots" => h.keyslots.push(idx.trim().parse().unwrap_or(0)),
                    "tokens" => h.tokens.push(val.trim().to_string()),
                    "digests" => h.digests.push(val.trim().to_string()),
                    _ => {}
                }
                continue;
            }
        }
        // Header fields are "Key:\tvalue".
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            match k.trim() {
                "Version" => h.version = v.parse().unwrap_or(0),
                "UUID" => h.uuid = v.to_string(),
                "Cipher" => h.cipher = Some(v.to_string()),
                "Cipher mode" => h.cipher_mode = Some(v.to_string()),
                "Hash" => h.hash = Some(v.to_string()),
                _ => {}
            }
        }
    }
    if h.version == 0 && h.uuid.is_empty() {
        None
    } else {
        Some(h)
    }
}

/// Dump LUKS header info for `path`. Errors when not a LUKS device.
pub fn luks_dump(path: &Path) -> io::Result<LuksHeader> {
    let out = run(&["luksDump", &path.display().to_string()])?;
    if !out.status.success() {
        return Err(io::Error::other(format!(
            "cryptsetup luksDump failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    parse_luks_dump(&String::from_utf8_lossy(&out.stdout))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "unparseable luksDump output"))
}

/// `cryptsetup status <name>` — is the mapper active?
pub fn is_active(name: &str) -> bool {
    run(&["status", name])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Format a device/file as LUKS2. `key_file` may be `None` (then
/// cryptsetup prompts — caller should pass a keyfile for batch use).
pub fn luks_format(path: &Path, key_file: Option<&Path>) -> io::Result<()> {
    let mut args: Vec<String> = vec![
        "luksFormat".into(),
        "--type".into(),
        "luks2".into(),
        "--batch-mode".into(),
        path.display().to_string(),
    ];
    if let Some(kf) = key_file {
        args.push("--key-file".into());
        args.push(kf.display().to_string());
    }
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(&arg_refs)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(gpg_like_err("luksFormat", &out))
    }
}

/// Open a LUKS device: `cryptsetup open <dev> <name>`.
pub fn luks_open(path: &Path, name: &str, key_file: Option<&Path>) -> io::Result<()> {
    let mut args: Vec<String> = vec!["open".into(), path.display().to_string(), name.to_string()];
    if let Some(kf) = key_file {
        args.push("--key-file".into());
        args.push(kf.display().to_string());
    }
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(&arg_refs)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(gpg_like_err("open", &out))
    }
}

/// Close a mapped device: `cryptsetup close <name>`.
pub fn luks_close(name: &str) -> io::Result<()> {
    let out = run(&["close", name])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(gpg_like_err("close", &out))
    }
}

fn gpg_like_err(op: &str, out: &std::process::Output) -> io::Error {
    io::Error::other(format!(
        "cryptsetup {op} failed ({}): {}",
        out.status,
        String::from_utf8_lossy(&out.stderr).trim()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_real_luksdump() {
        let text = "LUKS header information\n\
                    Version:\t2\n\
                    Epoch:\t3\n\
                    Metadata area:\t16384 [bytes]\n\
                    Keyslots area:\t16744448 [bytes]\n\
                    UUID:\t12345678-1234-1234-1234-123456789abc\n\
                    Label:\t(sigmaos)\n\
                    Subsystem:\t(tpm2)\n\
                    Flags:\t\n\
                    \n\
                    Data segments:\n\
                      0: crypt\n\
                    \n\
                    Keyslots:\n\
                      0: luks2\n\
                      1: luks2\n\
                    \n\
                    Tokens:\n\
                      0: systemd-tpm2\n\
                    \n\
                    Digests:\n\
                      0: pbkdf2\n\
                      1: argon2id\n\
                    \n\
                    Segments:\n\
                      0: crypt\n";
        let h = parse_luks_dump(text).unwrap();
        assert_eq!(h.version, 2);
        assert_eq!(h.uuid, "12345678-1234-1234-1234-123456789abc");
        assert_eq!(h.keyslots, vec![0, 1]);
        assert_eq!(h.tokens, vec!["systemd-tpm2"]);
        assert_eq!(h.digests, vec!["pbkdf2", "argon2id"]);
        assert!(parse_luks_dump("not a luks dump").is_none());
    }

    #[test]
    fn is_luks_rejects_plain_file() {
        let f = std::env::temp_dir().join(format!("sigcrypt-{}", std::process::id()));
        std::fs::write(&f, b"hello").unwrap();
        assert!(!is_luks(&f));
        let _ = std::fs::remove_file(&f);
    }
}
