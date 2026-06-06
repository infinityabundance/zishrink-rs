//! Per-rule regression fixtures.
//!
//! Each `tests/fixtures/rules/<unit>.in` is a real snippet from the pinned 2026b
//! `main.zi`; each `<unit>.out` is the corresponding **`awk -f zishrink.awk`
//! oracle output** (so the expectations cannot be a hand-port error). Each unit
//! isolates transformation classes:
//!
//! * `zone_us`     — `Zone`/`Rule` shortening, rule-name abbreviation (`US`→`u`),
//!   time/weekday/month compaction, continuation lines, zone sort.
//! * `unused_rule` — an unreferenced rule is omitted; a referenced one kept.
//! * `links`       — `Link`→`L`, input order (main form).
//! * `comment_ws`  — comment stripping + whitespace normalization.
//! * `vanguard`    — `max`→`m` (vs `ma`) and links sorted by destination.
//!
//! The full proof is the byte-identical full-source oracle (`oracle.rs`); these
//! localise any regression to a transformation class.

use std::fs;
use std::path::PathBuf;

use zishrink_rs::{shrink, Options};

const DEPS: &str = "ziguard.awk africa antarctica asia australasia europe \
northamerica southamerica etcetera factory backward zishrink.awk";

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rules")
}

fn opts(dataform: &str) -> Options {
    Options {
        dataform: dataform.to_string(),
        deps: DEPS.to_string(),
        redo: "posix_only".to_string(),
        version: "t".to_string(),
    }
}

fn check(stem: &str, dataform: &str) {
    let dir = fixtures_dir();
    let input = fs::read_to_string(dir.join(format!("{stem}.in")))
        .unwrap_or_else(|e| panic!("read {stem}.in: {e}"));
    let expected = fs::read_to_string(dir.join(format!("{stem}.out")))
        .unwrap_or_else(|e| panic!("read {stem}.out: {e}"));
    let got = shrink(&input, &opts(dataform));
    assert_eq!(
        got, expected,
        "zishrink-rs output for unit '{stem}' ({dataform}) diverged from the awk oracle"
    );
}

#[test]
fn zone_and_rule_abbreviation() {
    check("zone_us", "main");
}

#[test]
fn unused_rule_omitted() {
    check("unused_rule", "main");
}

#[test]
fn links_main_order() {
    check("links", "main");
}

#[test]
fn comment_and_whitespace() {
    check("comment_ws", "main");
}

#[test]
fn vanguard_maxmin_and_link_sort() {
    check("vanguard", "vanguard");
}
