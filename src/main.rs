//! sigmaos-mint-encryption-tool — LUKS device management, delegating
//! to the system `cryptsetup` binary (like mint's Disks/encryption tool).

use std::process::{exit, Command};

fn usage() -> ! {
    eprintln!("usage: sigmaos-mint-encryption-tool <command> [args]");
    eprintln!("commands:");
    eprintln!("  luks-format <device> [--cipher C] [--key-size BITS]   format LUKS2");
    eprintln!("  open <device> <name> [--key-file F]                unlock to /dev/mapper/<name>");
    eprintln!("  close <name>                                       lock mapper device");
    eprintln!("  status [device|name]                               show LUKS status");
    eprintln!("  luks-dump <device>                                 dump LUKS header info");
    eprintln!("  is-luks <device>                                   exit 0 if LUKS-formatted");
    exit(2);
}

fn run(args: &[String]) -> i32 {
    let status = Command::new("cryptsetup")
        .args(args)
        .status()
        .unwrap_or_else(|e| {
            eprintln!("sigmaos-mint-encryption-tool: cryptsetup: {e}");
            exit(127);
        });
    status.code().unwrap_or(1)
}

fn opt_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn strip_flags(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a.starts_with("--") {
            skip = true; // flag with value
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let positional = strip_flags(&args[1..]);
    let code = match args[0].as_str() {
        "luks-format" => {
            let Some(dev) = positional.first() else {
                usage()
            };
            let mut cargs = vec!["luksFormat".to_string(), dev.clone()];
            if let Some(c) = opt_value(&args[1..], "--cipher") {
                cargs.push("--cipher".into());
                cargs.push(c);
            }
            if let Some(k) = opt_value(&args[1..], "--key-size") {
                cargs.push("--key-size".into());
                cargs.push(k);
            }
            run(&cargs)
        }
        "open" => {
            if positional.len() < 2 {
                usage();
            }
            let mut cargs = vec![
                "open".to_string(),
                positional[0].clone(),
                positional[1].clone(),
            ];
            if let Some(kf) = opt_value(&args[1..], "--key-file") {
                cargs.push("--key-file".into());
                cargs.push(kf);
            }
            run(&cargs)
        }
        "close" => {
            let Some(name) = positional.first() else {
                usage()
            };
            run(&["close".to_string(), name.clone()])
        }
        "status" => {
            if positional.is_empty() {
                run(&["status".to_string()])
            } else {
                run(&["status".to_string(), positional[0].clone()])
            }
        }
        "luks-dump" => {
            let Some(dev) = positional.first() else {
                usage()
            };
            run(&["luksDump".to_string(), dev.clone()])
        }
        "is-luks" => {
            let Some(dev) = positional.first() else {
                usage()
            };
            let code = run(&["isLuks".to_string(), dev.clone()]);
            println!("{}: {}", dev, if code == 0 { "LUKS" } else { "not LUKS" });
            code
        }
        other => {
            eprintln!("sigmaos-mint-encryption-tool: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
