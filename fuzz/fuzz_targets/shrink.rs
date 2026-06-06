#![no_main]
//! The compactor must never panic on arbitrary "profile" input, for any form.
use libfuzzer_sys::fuzz_target;
use zishrink_rs::{shrink, Options};

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data).into_owned();
    for df in ["main", "vanguard", "rearguard"] {
        let opt = Options {
            dataform: df.to_string(),
            deps: "ziguard.awk africa zishrink.awk".to_string(),
            redo: "posix_only".to_string(),
            version: "fuzz".to_string(),
        };
        let _ = shrink(&s, &opt);
    }
});
