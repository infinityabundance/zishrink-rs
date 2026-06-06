#![no_main]
//! The pure helpers (substr index arithmetic, record detection, the full shrink)
//! must never panic on arbitrary input.
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    zishrink_rs::__fuzz_helpers(&s);
});
