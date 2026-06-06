//! `zishrink-rs` — CLI front end for the [`zishrink_rs`] transform.
//!
//! Mirrors the upstream Makefile invocation of `zishrink.awk`: it reads a
//! profile (`main.zi` etc., the output of `ziguard.awk`) and writes the compact
//! `tzdata.zi`. The `-v` AWK variables become flags:
//!
//! ```text
//! zishrink-rs --version 2026b < main.zi > tzdata.zi
//! zishrink-rs --version 2026b --dataform main --redo posix_only main.zi > tzdata.zi
//! ```
#![forbid(unsafe_code)]

use std::io::{self, Read, Write};
use std::process::ExitCode;

use zishrink_rs::{shrink, Options};

const DEFAULT_DEPS: &str = "ziguard.awk africa antarctica asia australasia europe \
northamerica southamerica etcetera factory backward zishrink.awk";

const USAGE: &str = "\
zishrink-rs — Rust port of upstream zishrink.awk (tzdb source compactor)

USAGE:
    zishrink-rs [OPTIONS] [FILE...]      # reads a profile (e.g. main.zi); writes tzdata.zi to stdout
    zishrink-rs [OPTIONS] < main.zi > tzdata.zi

OPTIONS:
    --version <V>      tzdb version string for the header (e.g. 2026b)   [default: unknown]
    --dataform <F>     main | vanguard | rearguard                       [default: main]
    --redo <R>         e.g. posix_only | posix_right                     [default: posix_only]
    --deps <LIST>      space-separated dependency list for the header    [default: the standard set]
    -h, --help         print this help
    -V, --version-info print the tool version
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("zishrink-rs: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut version = "unknown".to_string();
    let mut dataform = "main".to_string();
    let mut redo = "posix_only".to_string();
    let mut deps = DEFAULT_DEPS.to_string();
    let mut files: Vec<String> = Vec::new();

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut take = |name: &str| -> Result<String, String> {
            args.next()
                .ok_or_else(|| format!("{name} requires a value"))
        };
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version-info" => {
                println!("zishrink-rs {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--version" => version = take("--version")?,
            "--dataform" => dataform = take("--dataform")?,
            "--redo" => redo = take("--redo")?,
            "--deps" => deps = take("--deps")?,
            "--" => {
                files.extend(args.by_ref());
                break;
            }
            s if s.starts_with('-') && s != "-" => {
                return Err(format!("unknown option '{s}' (try --help)"));
            }
            _ => files.push(arg),
        }
    }

    let input = if files.is_empty() {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("reading stdin: {e}"))?;
        buf
    } else {
        let mut buf = String::new();
        for f in &files {
            buf.push_str(&std::fs::read_to_string(f).map_err(|e| format!("reading {f}: {e}"))?);
        }
        buf
    };

    let opt = Options {
        dataform,
        deps,
        redo,
        version,
    };
    let out = shrink(&input, &opt);
    io::stdout()
        .write_all(out.as_bytes())
        .map_err(|e| format!("writing stdout: {e}"))?;
    Ok(())
}
