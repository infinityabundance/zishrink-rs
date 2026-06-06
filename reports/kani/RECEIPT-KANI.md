# RECEIPT — ZISHRINK-RS.1 Kani bounded proof — 2026-06-06

> **Claim (binding):** *Kani proves the sharp invariant on `substr` — the only place zishrink-rs does
> 1-based `&str` index arithmetic. The regex-driven transform is covered by the awk oracle and by
> fuzzing, not Kani (reduced-surface doctrine).*

## Harness (`src/lib.rs`, `#[cfg(kani)] mod kani_harness`)

| harness | invariant | result |
|---|---|---|
| `substr_is_in_bounds` (`#[kani::unwind(6)]`) | for any 4-byte ASCII string and any small `m`/`n` (incl. negatives), `substr(s, m, n)` never panics (no mid-char / out-of-range slice) and returns a slice no longer than `s` | ✅ SUCCESSFUL |

**Headline: 1 bounded proof verified · 0 failed.**

`substr`/`substr_from` are the only helpers doing manual 1-based→0-based index arithmetic on a `&str`;
the proof pins that their `floor_boundary`-clamped slices stay in bounds on a char boundary (the panic
vector fuzzing also exercises). The compaction transform itself (regex `sub`/`gsub`/`match`) is out of
CBMC's reach and is proven instead by the byte-identical awk oracle (`tests/oracle.rs`, the 48-release
full-chain campaign) and fuzzed (`reports/fuzz/`).

## Run

```sh
cargo kani
```

Toolchain: Kani (CBMC backend). The `#[cfg(kani)]` module is excluded from normal builds; `cfg(kani)` is
declared in `Cargo.toml` so `clippy -D warnings` stays green.
