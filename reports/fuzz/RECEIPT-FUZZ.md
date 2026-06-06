# RECEIPT — ZISHRINK-RS.1 fuzzing — 2026-06-06

> **Claim (binding):** *zishrink-rs's `shrink` and pure helpers were fuzzed; no crash was found in a
> bounded smoke run. A fuzz target existing is not a fuzz result; this records a smoke run, not
> saturation.*

## Harness

Detached `fuzz/` crate (empty `[workspace]` → never compiled by the parent gate). Two libFuzzer targets:

| target | surface | input |
|---|---|---|
| `shrink` | `shrink(...)` for all three forms — the hostile-input surface | arbitrary bytes → `from_utf8_lossy` → profile text |
| `helpers` | `substr`/`substr_from` index arithmetic, `is_record_line`, and the full `shrink`, via `__fuzz_helpers` | arbitrary bytes |

Corpus seeded from the per-rule fixtures + a real `main.zi` head + time/weekday/`Asia` token seeds.
**Toolchain:** `cargo-fuzz 0.13.1`, `rustc 1.98.0-nightly`, libFuzzer + AddressSanitizer, x86_64-linux,
`debug-assertions` + `overflow-checks` on.

## Result

| target | runs | wall | crashes | exit |
|---|---|---|---|---|
| `shrink`  | **1,743** | 21 s | **0** | 0 |
| `helpers` | **5,907** | 21 s | **0** | 0 |

**No findings in this smoke run.** The one known panic vector — `substr`/`substr_from` slicing a `&str`
at a non-char-boundary on hostile **non-ASCII** input — was hardened *before* fuzzing (`floor_boundary`
clamps the byte indices to char boundaries; a no-op on ASCII tzdb data, so the oracle byte-identity and
the 38-release campaign are unchanged). The fuzzer confirms it: 0 crashes over both targets.

## Non-claims

- A **bounded smoke run**, **not** saturation / a 24h campaign. No exhaustiveness is claimed.
- "No crash in this run" ≠ "no possible crash". Results are for this host / libFuzzer+ASan build / corpus.

## Reproduce

```sh
cd fuzz
cargo +nightly fuzz run shrink  -- -max_total_time=20
cargo +nightly fuzz run helpers -- -max_total_time=20
```
