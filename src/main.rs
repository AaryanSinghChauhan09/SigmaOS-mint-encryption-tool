// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-mint-encryption-tool — LUKS management CLI.
//!
//! Commands:
//!   is-luks <path>              — probe for a LUKS header
//!   dump <path>                 — show parsed luksDump header info
//!   status <mapper-name>        — is a mapped device active
//!   format <path> [--key-file F]— luksFormat (DESTRUCTIVE, needs --yes)
//!   open <path> <name> [--key-file F]
//!   close <name>

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mint_encryption_tool::{is_active, is_luks, luks_close, luks_dump, luks_format, luks_open};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-mint-crypt: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-mint-crypt <command>\n\
         \n\
         commands:\n\
         \x20 is-luks <path>\n\
         \x20 dump <path>\n\
         \x20 status <mapper-name>\n\
         \x20 format <path> --yes [--key-file F]\n\
         \x20 open <path> <name> [--key-file F]\n\
         \x20 close <name>";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn opt_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let Some((cmd, rest)) = args.split_first() else {
        usage();
    };
    match cmd.as_str() {
        "is-luks" => {
            let Some(p) = rest.first() else {
                return fail("usage: is-luks <path>");
            };
            if is_luks(Path::new(p)) {
                println!("{p}: LUKS");
                ExitCode::SUCCESS
            } else {
                println!("{p}: not LUKS");
                ExitCode::FAILURE
            }
        }
        "dump" => {
            let Some(p) = rest.first() else {
                return fail("usage: dump <path>");
            };
            match luks_dump(Path::new(p)) {
                Ok(h) => {
                    println!("version:   {}", h.version);
                    println!("uuid:      {}", h.uuid);
                    if let Some(c) = &h.cipher {
                        println!("cipher:    {c}");
                    }
                    if let Some(c) = &h.cipher_mode {
                        println!("mode:      {c}");
                    }
                    if let Some(hh) = &h.hash {
                        println!("hash:      {hh}");
                    }
                    println!("keyslots:  {}", h.keyslots.len());
                    for t in &h.tokens {
                        println!("token:     {t}");
                    }
                    for d in &h.digests {
                        println!("digest:    {d}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "status" => {
            let Some(name) = rest.first() else {
                return fail("usage: status <mapper-name>");
            };
            if is_active(name) {
                println!("{name}: active");
                ExitCode::SUCCESS
            } else {
                println!("{name}: inactive");
                ExitCode::FAILURE
            }
        }
        "format" => {
            let Some(p) = rest.first() else {
                return fail("usage: format <path> --yes [--key-file F]");
            };
            if !rest.iter().any(|a| a == "--yes") {
                return fail("format destroys data — pass --yes to confirm");
            }
            let kf = opt_value(rest, "--key-file").map(PathBuf::from);
            match luks_format(Path::new(p), kf.as_deref()) {
                Ok(()) => {
                    println!("formatted {p} as LUKS2");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "open" => {
            let (Some(p), Some(name)) = (rest.first(), rest.get(1)) else {
                return fail("usage: open <path> <name> [--key-file F]");
            };
            let kf = opt_value(rest, "--key-file").map(PathBuf::from);
            match luks_open(Path::new(p), name, kf.as_deref()) {
                Ok(()) => {
                    println!("opened {p} as /dev/mapper/{name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "close" => {
            let Some(name) = rest.first() else {
                return fail("usage: close <name>");
            };
            match luks_close(name) {
                Ok(()) => {
                    println!("closed {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}
