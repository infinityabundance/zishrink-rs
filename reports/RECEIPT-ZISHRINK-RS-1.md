# RECEIPT — ZISHRINK-RS.1 (Rust port of upstream `zishrink.awk`) — 2026-06-06

> **Claim (binding):** *zishrink-rs ports the upstream `zishrink.awk` (pinned tzdb-2026b, sha256
> `ff6e7e88…`) into Rust, reproduces the compact `tzdata.zi` **byte-identically** to the real `awk`
> oracle — which is the `tzdata.zi` IANA distributes — and is proven across all IANA releases via the
> full producer chain. It does not redefine tzdb source policy, claim civil-time truth, or replace
> upstream authority.*

## What shipped

| component | file |
|---|---|
| compactor library (faithful port, AWK line-cited) | `src/lib.rs` (`#![forbid(unsafe_code)]`) |
| CLI (`zishrink-rs … < main.zi > tzdata.zi`) | `src/main.rs` |
| full-source oracle test (SHA-pinned) + count-preservation | `tests/oracle.rs` |
| 5 per-rule regression fixtures (awk-derived) | `tests/rules.rs`, `tests/fixtures/rules/` |
| Kani bounded proof | `src/lib.rs` `#[cfg(kani)] mod kani_harness` |
| detached fuzz crate | `fuzz/` |

Single dependency: `regex`. `sha2` is a test-only dev-dep.

## Acceptance — all met

| # | gate | result |
|---|---|---|
| 1 | Admit upstream `zishrink.awk` + input + output (hash + signature) | ✓ `reports/admission/`: bundle `ffad46a0…` + GOODSIG; `zishrink.awk` `ff6e7e88…`; `main.zi` `e0225823…`; `tzdata.zi` `e500467b…` |
| 2 | Detached tool, no compiler-core change | ✓ standalone crate; not part of `zic-rs`/`ziguard-rs` |
| 3 | Reproduce pinned 2026b output **byte-identical** | ✓ `tzdata.zi e500467b…` == awk oracle **==** the `tzdata.zi` shipped in the bundle |
| 4 | Sweep signed release bundles, port-bug vs script-evolution | ✓ `reports/release-all/`: 48 bundles, full chain on 38; **A = 38/38** (0 port bugs); 7 reproduce exactly; 31 script-evolution |
| 5 | Generated output compiles (reference `zic`, `zic-rs`) | ✓ `zic` 38/38 in the sweep; `zic` + `zic-rs` both compile 2026b output → **598 TZif**, identical trees |
| 6 | Per-transformation-class behaviour | ✓ 5 awk-derived fixtures (zone/rule abbrev, unused-rule omit, links, comment/whitespace, vanguard max→m + link sort) |
| 7 | Hostile-input / fuzz | ✓ `reports/fuzz/`: `shrink` + helpers, 0 crashes (one panic vector pre-hardened) |
| 8 | Formal microproof | ✓ `reports/kani/`: `substr` index-bounds (the only 1-based `&str` arithmetic) |
| 9 | Gate | ✓ `fmt` · `clippy -D warnings` · **7 tests** · oracle byte-identity |

## The gold standard

The full Rust-driven producer chain `ziguard.awk → main.zi → zishrink-rs → tzdata.zi` reproduces the
**exact `tzdata.zi` IANA distributes**, byte-for-byte, for 2026b (`e500467b…`) and for all 7 releases
shipping the current `zishrink.awk` (2024a→2026b). See `reports/release-all/RECEIPT-ALL-RELEASES.md`.

## Place in the ecosystem

```text
ziguard.awk / ziguard-rs   source-profile transformation   (-> main.zi)
zishrink.awk / zishrink-rs  compact-source emission         (-> tzdata.zi)   <- this crate
zic / zic-rs                compilation to TZif
zdump / zdump-rs            behaviour witness
```

## Non-claims

- Does **not** redefine tzdb source policy / define a new compact format.
- Does **not** claim civil-time truth or replace upstream IANA authority.
- Does **not** reproduce **older** releases' shipped `tzdata.zi` (those used an earlier `zishrink.awk` —
  the script's difference, recorded in the campaign, not a port error).
- The rule-name abbreviations are not a tzdb API (upstream may change them arbitrarily); they are
  reproduced, not standardised.
- `PACKRATDATA`/`PACKRATLIST` non-default `ddeps` header ordering is emitted in declaration order; the
  primary target (2026b default) has empty `ddeps`.

## Reproduce

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test   # gate (7 tests)
bash lab/releases/run.sh                                                        # full-chain campaign
cargo kani && ( cd fuzz && cargo +nightly fuzz run shrink -- -max_total_time=60 )
```
