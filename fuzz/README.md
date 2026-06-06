# zishrink-rs fuzzing

A **detached** `cargo-fuzz` crate (empty `[workspace]` → the parent gate never compiles it).

## Targets
- **`shrink`** — `shrink(...)` over arbitrary profile bytes, all three forms; must never panic.
- **`helpers`** — `substr`/`substr_from`/`is_record_line` + the full transform via the
  `fuzzing`-feature-gated `__fuzz_helpers`.

## Run
```sh
cargo +nightly fuzz run shrink  -- -max_total_time=60
cargo +nightly fuzz run helpers -- -max_total_time=60
```

> A fuzz target existing is **not** a fuzz result. A run is admitted only by a receipt
> (`../reports/fuzz/`). A smoke run is **not** saturation.
