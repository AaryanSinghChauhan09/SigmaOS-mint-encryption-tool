// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use mint_encryption_tool::{is_luks, parse_luks_dump};
use std::process::Command;

#[test]
fn parse_luks_dump_extracts_header_fields() {
    // Arrange
    let sample = "\
LUKS header information
Version:       \t2
UUID:          \t11111111-2222-3333-4444-555555555555
Cipher name:   \taes
Cipher mode:   \txts-plain64
";

    // Act
    let hdr = parse_luks_dump(sample).expect("parse dump");

    // Assert
    assert_eq!(hdr.version, 2);
    assert_eq!(hdr.uuid, "11111111-2222-3333-4444-555555555555");
    assert_eq!(hdr.cipher.as_deref(), Some("aes"));
}

#[test]
fn is_luks_returns_false_for_plain_file_and_cli_help_succeeds() {
    // Arrange
    let tmp = std::env::temp_dir().join(format!(
        "sigmaos-mint-crypt-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&tmp, b"not a luks volume").unwrap();
    let bin = env!("CARGO_BIN_EXE_SigmaOS-mint-encryption-tool");

    // Act
    let luks = is_luks(&tmp);
    let help = Command::new(bin).arg("--help").output().expect("help");
    let no_args = Command::new(bin).output().expect("no args");

    // Assert
    assert!(!luks);
    assert!(help.status.success());
    assert_eq!(no_args.status.code(), Some(2));
    let _ = std::fs::remove_file(&tmp);
}
