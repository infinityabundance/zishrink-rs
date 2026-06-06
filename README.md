# zishrink-rs

A faithful Rust port of upstream **`zishrink.awk`** — the IANA tzdb *source compactor* that converts a
profile (`main.zi`, the output of `ziguard.awk`) into the small distributed **`tzdata.zi`**. `zic`
treats the shrunk output as identical to its input.

```text
ziguard.awk / ziguard-rs    source-profile transform   (-> main.zi)
zishrink.awk / zishrink-rs   compact-source emission    (-> tzdata.zi)   <- this crate
zic / zic-rs                 compilation to TZif
zdump / zdump-rs             behaviour witness
```

zishrink-rs is the second producer-side counterpart in the Rust tzdb tooling ecosystem (after
[`ziguard-rs`](https://github.com/infinityabundance/ziguard-rs)), alongside
[`zic-rs`](https://github.com/infinityabundance/zic-rs) (the compiler) and
[`zdump-rs`](https://github.com/infinityabundance/zdump-rs) (the witness). It does **not** redefine tzdb
source policy; it reproduces the upstream compaction.

## Install / use

```sh
cargo install zishrink-rs
```

Mirrors the upstream Makefile invocation (`zishrink.awk` runs on `main.zi`); the `-v` AWK variables are flags:

```sh
# build main.zi with ziguard(-rs), then shrink it:
ziguard-rs --format main africa … backward > main.zi
zishrink-rs --version 2026b < main.zi > tzdata.zi
# or with explicit fields (defaults shown):
zishrink-rs --version 2026b --dataform main --redo posix_only main.zi > tzdata.zi
```

## Correctness — how it's proven

Not asserted from the code; it is the **byte-identical** match against the real `awk` oracle and the
upstream-distributed `tzdata.zi`.

- **Full-source oracle** (`tests/oracle.rs`): over the pinned tzdb-2026b `main.zi` (sha256 `e0225823…`),
  the produced `tzdata.zi` matches sha256 **`e500467b…`** — the value `zishrink.awk` produces, which is
  **byte-for-byte the `tzdata.zi` IANA distributes** in the 2026b bundle. Admitted source `ffad46a0…` +
  OpenPGP GOODSIG (Paul Eggert).
- **All IANA releases, full chain** (`reports/release-all/`): across **48** signed bundles (2016g→2026b),
  over the real chain `ziguard.awk → main.zi → zishrink.awk → tzdata.zi`, zishrink-rs is **byte-identical
  to the 2026b `zishrink.awk` it ports for all 38 releases that run the chain** (zero port bugs),
  reproduces the **distributed** `tzdata.zi` for the 7 releases on the current script, and produces a
  `tzdata.zi` that reference `zic` **compiles (38/38)**. Older differences are the script's own evolution
  (recorded, not hidden).
- **Output compiles** — the 2026b output compiles via both `zic` and `zic-rs` to **598 TZif files**,
  identical trees.
- **Per-rule fixtures** (`tests/rules.rs`): zone/rule abbreviation, unused-rule omission, links,
  comment/whitespace, and the vanguard path (`max`→`m`, links sorted by destination) — each an
  awk-derived golden.
- **Kani** (`reports/kani/`): a bounded proof on `substr` (the only 1-based `&str` index arithmetic).
- **Fuzzing** (`reports/fuzz/`): `shrink` + helpers; 0 crashes (one panic vector pre-hardened).

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test   # the gate
```

## What this does and does not claim

**It claims:** to reproduce the **2026b** `zishrink.awk` compaction byte-for-byte for admitted releases,
and to reproduce the distributed `tzdata.zi` where the upstream script is unchanged.

**It does not claim:** to redefine tzdb source policy or define a new compact format; civil-time truth or
to replace upstream IANA authority; to reproduce **older** releases' shipped `tzdata.zi` (those used an
earlier `zishrink.awk`); that the rule-name abbreviations are an API (upstream may change them).

Single dependency: `regex`. The crate's own code is `#![forbid(unsafe_code)]`.

## License

Apache-2.0. Upstream `zishrink.awk` is in the public domain (Paul Eggert); this is an independent Rust
reimplementation.
