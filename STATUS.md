# STATUS — zishrink-rs

**ZISHRINK-RS.1 — sealed.** A faithful Rust port of upstream `zishrink.awk`, the IANA tzdb source
compactor (a profile `main.zi` → the small distributed `tzdata.zi`).

## Live status

- **2026b `tzdata.zi` byte-identical to the `awk` oracle** — sha256 `e500467b589740d2…`, which is
  **byte-for-byte the `tzdata.zi` IANA distributes** in the bundle; admitted source `ffad46a0…` +
  OpenPGP **GOODSIG** (Paul Eggert `7E37…7E34`).
- **Full producer chain proven across all IANA releases** (`ziguard.awk → main.zi → zishrink.awk →
  tzdata.zi`): **48** signed bundles; full chain runs on **38**; **port fidelity A = 38/38** (rs ==
  2026b-zishrink, **0 port bugs**); **distributed `tzdata.zi` reproduced byte-for-byte for 7/7** releases
  on the current script; **`zic`-compiles 38/38** (592–598 TZif). 31 older = script-evolution (recorded).
- **Output compiles** via both `zic` and `zic-rs` → **598 TZif** files, identical trees.
- **5 per-rule fixtures** (zone/rule abbrev · unused-rule omit · links · comment/whitespace · vanguard
  `max`→`m` + link sort) — awk-derived.
- **Kani** bounded proof on `substr` (the only 1-based `&str` index arithmetic).
- **Fuzzing** `shrink` + helpers, 0 crashes (one panic vector pre-hardened).
- own crate **`#![forbid(unsafe_code)]`**; gate: `fmt` · `clippy -D warnings` · **7 tests**.

## Published

- **crates.io:** `zishrink-rs` v0.1.0 (Apache-2.0) — `cargo install zishrink-rs`
- **GitHub:** <https://github.com/infinityabundance/zishrink-rs>

## Place in the ecosystem

```text
ziguard-rs    source-profile transform   (-> main.zi)
zishrink-rs   compact-source emission     (-> tzdata.zi)   <- this crate
zic-rs        compilation to TZif
zdump-rs      behaviour witness
```

The Rust tzdb producer pipeline is now end-to-end Rust-native: *transform → shrink → compile → witness*.

## Receipts

- [`reports/RECEIPT-ZISHRINK-RS-1.md`](reports/RECEIPT-ZISHRINK-RS-1.md) — the seal
- [`reports/admission/`](reports/admission/) · [`reports/release-all/`](reports/release-all/) (full-chain
  campaign) · [`reports/kani/`](reports/kani/) · [`reports/fuzz/`](reports/fuzz/)

## Non-claims

Does **not** redefine tzdb source policy, define a new compact format, claim civil-time truth, replace
upstream IANA authority, or reproduce **older** releases' shipped `tzdata.zi` (those used an earlier
`zishrink.awk`). The rule-name abbreviations are not an API. Bounded to the admitted releases, this
oracle awk, this `zic`, this host.
