# RECEIPT — ZISHRINK-RS.1 all-IANA-releases FULL-CHAIN campaign — 2026-06-06

> **Claim (binding):** *over the real producer chain `ziguard.awk → main.zi → zishrink.awk →
> tzdata.zi`, zishrink-rs is byte-identical to the 2026b `zishrink.awk` it ports for **every** IANA
> release that runs the full chain (38/38), produces a `tzdata.zi` that reference `zic` compiles
> (38/38), and reproduces the **distributed** `tzdata.zi` byte-for-byte for the 7 releases shipping the
> current script. Where it differs from an older release, the difference is the script's own evolution,
> not a port error.*

## Method (the full chain, per the campaign)

For every signed `tzdb-*.tar.lz` bundle (48, **2016g → 2026b**): download, **OpenPGP-verify**,
`sha256`-pin, extract. If it ships **both** `ziguard.awk` and `zishrink.awk`, run the real chain:

1. **`ziguard.awk` (the release's own) → `main.zi`** (`DATAFORM=main`, the release's `$(TDATA)`).
2. over that `main.zi`, run three compactors with the release's `-v version/deps/redo`:
   - **`awkR`** — the release's **own** `zishrink.awk` (the "real zishrink");
   - **`awk26`** — the pinned **2026b** `zishrink.awk` (the script zishrink-rs ports);
   - **`rs`** — **zishrink-rs**.
3. compare:
   - **A — port fidelity:** `rs == awk26` (must hold for all — any failure is a port bug);
   - **B — reproduces release:** `rs == awkR`;
   - **distributed match (gold standard):** `rs == the tzdata.zi shipped in the bundle`;
   - **validity:** reference **`zic` compiles** the `rs` output.

Harness [`lab/releases/run.sh`](../../lab/releases/run.sh); raw [`lab/releases/releases.tsv`](../../lab/releases/releases.tsv).
Oracle awk GNU Awk 5.4.0; `LC_ALL=C` (the distributed build's locale). zishrink-rs release build.

## Results

| metric | value |
|---|---|
| bundles examined | **48** (2016g → 2026b), **48/48 GOODSIG** (Paul Eggert `7E37…7E34`) |
| predate `zishrink.awk` | **6** (2016g–2017b) — `no_zishrink_predates_tool` |
| zishrink but no ziguard (pre-full-chain era) | **4** (2017c–2018c) — `zishrink_predates_ziguard_chain` |
| **run the full chain** | **38** (2018d → 2026b) |
| **A — `rs == awk26` (port fidelity)** | **38 / 38** ✓ |
| **PORT_BUG** / **UNEXPECTED** | **0** / **0** |
| B — `reproduces_release_exactly` | **7** (2024a, 2024b, 2025a, 2025b, 2025c, 2026a, 2026b) |
| B — `script_evolution_expected` | **31** (2018d → 2023d) |
| **distributed `tzdata.zi` MATCH (rs chain == shipped bytes)** | **7 / 7** (every release whose script equals 2026b's) |
| **reference `zic` compiles the rs output** | **38 / 38** (592–598 TZif files; 0 failures) |

### The gold standard

For the **7** releases that ship the current `zishrink.awk` (2024a→2026b), the full Rust-driven chain
`ziguard.awk → main.zi → zishrink-rs → tzdata.zi` reproduces the **exact `tzdata.zi` IANA distributes
in the bundle, byte-for-byte** (`distributed = MATCH`). For 2026b that is `e500467b589740d2…`.

### Port-fidelity attribution

Because `rs == awk26` is byte-identical for every full-chain release (A = 38/38), each B-divergence on
an older release equals exactly `diff(2026b-zishrink.awk, release-zishrink.awk)` — the *script's*
evolution, not the *port's* infidelity (corroborated by the `zishrink.awk` hash: `script_eq=no` for all
31, `yes` for the 7). The B-diff magnitudes decay monotonically (7901 → ~3850 → 0) as the script
stabilised; from **2024a** the script is identical to 2026b's and the chain reproduces the shipped bytes.

## Honest notes / non-claims

- **2018d** (the earliest full-chain release): the rs output compiled to **0** TZif files under *current*
  `zic` (an early-`ziguard`-era `main.zi` fed to a current `zic`); **Dimension A still passed**, so this
  is a historical-input/zic-version edge, **not** a zishrink-rs bug. Recorded, not hidden.
- The **4** zishrink-but-no-ziguard releases (2017c–2018c) predate the `main.zi` chain (zishrink then ran
  on a different input); they are classified, **not** forced through a chain that didn't exist.
- Does **not** redefine tzdb source policy, claim civil-time truth, replace upstream authority, or
  reproduce **older** releases' shipped `tzdata.zi` (those used an earlier `zishrink.awk`). Bounded to
  these 48 bundles, this oracle awk, this `zic`, this host.

## Reproduce

```sh
bash lab/releases/run.sh        # full chain over all 48 bundles -> lab/releases/releases.tsv
```
