//! Full-source oracle test (the primary correctness proof).
//!
//! Runs the transform over the pinned tzdb-2026b `main.zi` (itself the output of
//! `ziguard.awk`, sha256 `e0225823…`) and asserts the SHA-256 of the produced
//! `tzdata.zi` equals the value `zishrink.awk` produces — which is **byte-for-byte
//! the `tzdata.zi` IANA distributes in the 2026b bundle** (`e500467b…`).
//!
//! `lab/oracle/` is excluded from the published crate, so when it is absent the
//! test **skips** rather than fails (set `ZISHRINK_MAIN_ZI` to a `main.zi`).

use std::path::PathBuf;

use sha2::{Digest, Sha256};
use zishrink_rs::{shrink, Options};

const SHA_TZDATA_2026B_MAIN: &str =
    "e500467b589740d2c0311c844896f2f3727ffc4baff7e82d65d0f8c1e7e6f0c1";

fn main_zi() -> Option<String> {
    if let Ok(p) = std::env::var("ZISHRINK_MAIN_ZI") {
        if let Ok(s) = std::fs::read_to_string(&p) {
            return Some(s);
        }
    }
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lab/oracle/main.zi");
    std::fs::read_to_string(p).ok()
}

fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn full_source_oracle_byte_identical() {
    let Some(input) = main_zi() else {
        eprintln!("SKIP full_source_oracle_byte_identical: lab/oracle/main.zi not found");
        return;
    };
    let opt = Options::main_2026b_like("2026b");
    let out = shrink(&input, &opt);
    assert_eq!(
        sha256_hex(&out),
        SHA_TZDATA_2026B_MAIN,
        "tzdata.zi sha256 diverged from the upstream/awk-oracle value"
    );
}

/// zic's contract: it must treat zishrink's output as identical to its input.
/// We check a structural proxy that's cheap and dependency-free — the shrunk
/// output preserves the zone and link *counts* of `main.zi`.
#[test]
fn preserves_zone_and_link_counts() {
    let Some(input) = main_zi() else {
        eprintln!("SKIP preserves_zone_and_link_counts: lab/oracle/main.zi not found");
        return;
    };
    let zones_in = input.lines().filter(|l| l.starts_with("Zone")).count();
    let links_in = input.lines().filter(|l| l.starts_with("Link")).count();

    let out = shrink(&input, &Options::main_2026b_like("2026b"));
    let zones_out = out.lines().filter(|l| l.starts_with("Z ")).count();
    let links_out = out.lines().filter(|l| l.starts_with("L ")).count();

    assert_eq!(zones_in, zones_out, "zone count changed by shrink");
    assert_eq!(links_in, links_out, "link count changed by shrink");
}
