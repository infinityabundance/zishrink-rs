# RECEIPT — ZISHRINK-RS.1 reference admission (tzdb-2026b) — 2026-06-06

> **Claim (binding):** *the oracle and source zishrink-rs is validated against are admitted by signature
> + hash, not assumed. The compactor script (`zishrink.awk`), its input (`main.zi`), and the produced
> `tzdata.zi` are pinned; the output matches the upstream-distributed bytes.*

## Bundle

| item | value |
|---|---|
| archive | `tzdb-2026b.tar.lz` |
| sha256 | `ffad46a04c8d1624197056630af475a35f3556d0887f028ac1bd33b7d47dc653` |
| OpenPGP | **GOODSIG** — key `7E37 92A9 D8AC F7D6 33BC 1588 ED97 E90E 62AA 7E34` ("Paul Eggert", fingerprint-anchored) |

## The oracle chain

| item | sha256 (prefix) | role |
|---|---|---|
| `ziguard.awk` | `e4600a2360b6…` | step 1: source → `main.zi` (the ziguard-rs crate ports this) |
| `main.zi` | `e0225823ae0c…` | zishrink input (the `DATAFORM=main` profile) |
| **`zishrink.awk`** | `ff6e7e886b01…` | step 2: the script zishrink-rs ports (line-cited in `src/lib.rs`) |
| `version` | `dc8a0d2d1d63…` | the `-v version` value (`2026b`) |

Oracle interpreter **GNU Awk 5.4.0**, `LC_ALL=C`. Invocation (Makefile `tzdata.zi` rule):
`LC_ALL=C awk -v dataform=main -v deps='ziguard.awk <TDATA> zishrink.awk' -v redo=posix_only -v version=2026b -f zishrink.awk main.zi`.

## Produced output (oracle == zishrink-rs == upstream-distributed)

| file | sha256 |
|---|---|
| **`tzdata.zi`** (2026b, main) | `e500467b589740d2c0311c844896f2f3727ffc4baff7e82d65d0f8c1e7e6f0c1` |

This is **byte-identical to the `tzdata.zi` shipped inside the 2026b bundle**, and (independently)
the file `zic-rs` admits as the pristine 2026b `tzdata.zi`.

## Reproduce

```sh
curl -sO https://data.iana.org/time-zones/releases/tzdb-2026b.tar.lz{,.asc}
sha256sum tzdb-2026b.tar.lz                      # ffad46a0…
gpg --verify tzdb-2026b.tar.lz.asc tzdb-2026b.tar.lz   # GOODSIG 7E37…7E34
bsdtar -xf tzdb-2026b.tar.lz && cd tzdb-2026b
awk -v DATAFORM=main -f ziguard.awk africa antarctica asia australasia europe \
    northamerica southamerica etcetera factory backward > main.zi
LC_ALL=C awk -v dataform=main \
  -v deps='ziguard.awk africa antarctica asia australasia europe northamerica southamerica etcetera factory backward zishrink.awk' \
  -v redo=posix_only -v version=2026b -f zishrink.awk main.zi | sha256sum   # e500467b…
```
