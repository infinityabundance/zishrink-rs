# Changelog

## 0.1.0

- Initial release. A faithful Rust port of upstream `zishrink.awk` (the tzdb source compactor):
  the produced `tzdata.zi` is **byte-identical** to the 2026b `awk` oracle — which is the `tzdata.zi`
  IANA distributes (sha256 `e500467b…`), with the admitted source pinned by sha256 + OpenPGP signature.
- Verified across 48 signed tzdb release bundles over the full producer chain
  (`ziguard.awk → main.zi → zishrink.awk → tzdata.zi`): byte-identical to the 2026b script for all 38
  releases that run the chain (zero port bugs), reproduces the distributed `tzdata.zi` for the 7 on the
  current script, and `zic`-compiles 38/38. Plus per-rule fixtures, a Kani bounded proof, and fuzzing.
- `#![forbid(unsafe_code)]`; single dependency `regex`.
