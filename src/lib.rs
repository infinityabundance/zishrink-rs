//! zishrink-rs — a faithful Rust port of upstream `zishrink.awk` (tzdb).
//!
//! `zishrink.awk` (Paul Eggert, public domain) is the tzdb source *compactor*:
//! it takes a profile (`main.zi` / `vanguard.zi` / `rearguard.zi`, the output of
//! `ziguard.awk`) and emits the small distributed `tzdata.zi` — `zic` treats the
//! shrunk output as identical to the input. This crate reproduces that exactly:
//!
//! ```text
//! ziguard.awk  -> main.zi      (source-profile transform; see the ziguard-rs crate)
//! zishrink.awk -> tzdata.zi    (this crate — compact source emission)
//! zic          -> TZif         (compilation; see the zic-rs crate)
//! ```
//!
//! ## Fidelity discipline
//!
//! This is a *port*, not a reimagining. Each step below mirrors a specific line
//! of the pinned tzdb-2026b `zishrink.awk` (sha256 `ff6e7e88…`); line numbers in
//! comments cite it. The AWK model is preserved: default whitespace field
//! splitting, `sub`/`gsub`/`match`+`substr` string surgery, and the gawk-specific
//! sorted output (`PROCINFO["sorted_in"]`, `LC_ALL=C`) that the distributed
//! `tzdata.zi` is built with. Correctness is the **byte-identical** match against
//! the real `awk` oracle, not a reading of this code (`tests/oracle.rs`).
#![forbid(unsafe_code)]

use regex::Regex;
use std::collections::HashMap;

/// Options matching the upstream Makefile `tzdata.zi` invocation
/// (`-v dataform=… -v deps=… -v redo=… -v version=…`).
#[derive(Clone, Debug)]
pub struct Options {
    /// `DATAFORM` — `main` / `vanguard` / `rearguard`.
    pub dataform: String,
    /// `deps` — the space-separated dependency list embedded in the header.
    pub deps: String,
    /// `REDO` — e.g. `posix_only` (the default) or `posix_right`.
    pub redo: String,
    /// the tzdb version string (from the `version` file), e.g. `2026b`.
    pub version: String,
}

impl Options {
    /// The defaults the upstream Makefile uses for the distributed `tzdata.zi`
    /// over the standard 10 region files.
    pub fn main_2026b_like(version: &str) -> Self {
        Options {
            dataform: "main".to_string(),
            deps: "ziguard.awk africa antarctica asia australasia europe \
                   northamerica southamerica etcetera factory backward zishrink.awk"
                .to_string(),
            redo: "posix_only".to_string(),
            version: version.to_string(),
        }
    }
}

// The 12 files the output normally depends on (zishrink.awk:333-344), in the
// AWK source's declaration order.
const DEFAULT_DEPS: [&str; 12] = [
    "africa",
    "antarctica",
    "asia",
    "australasia",
    "backward",
    "etcetera",
    "europe",
    "factory",
    "northamerica",
    "southamerica",
    "ziguard.awk",
    "zishrink.awk",
];

// The fixed rule-name abbreviation table (zishrink.awk:45-146), verbatim.
// Rule names are not part of the tzdb API; these short forms exist only for
// compression and may change arbitrarily upstream.
const RULE_TABLE: [(&str, &str); 97] = [
    ("Arg", "A"),
    ("Brazil", "B"),
    ("Canada", "C"),
    ("Denmark", "D"),
    ("EU", "E"),
    ("France", "F"),
    ("GB-Eire", "G"),
    ("Halifax", "H"),
    ("Italy", "I"),
    ("Jordan", "J"),
    ("Egypt", "K"),
    ("Libya", "L"),
    ("Morocco", "M"),
    ("Neth", "N"),
    ("Poland", "O"),
    ("Palestine", "P"),
    ("Cuba", "Q"),
    ("Russia", "R"),
    ("Syria", "S"),
    ("Turkey", "T"),
    ("Uruguay", "U"),
    ("Vincennes", "V"),
    ("Winn", "W"),
    ("Mongol", "X"),
    ("NT_YK", "Y"),
    ("Zion", "Z"),
    ("Austria", "a"),
    ("Belgium", "b"),
    ("C-Eur", "c"),
    ("Algeria", "d"),
    ("E-Eur", "e"),
    ("Taiwan", "f"),
    ("Greece", "g"),
    ("Hungary", "h"),
    ("Iran", "i"),
    ("StJohns", "j"),
    ("Chatham", "k"),
    ("Lebanon", "l"),
    ("Mexico", "m"),
    ("Tunisia", "n"),
    ("Moncton", "o"),
    ("Port", "p"),
    ("Albania", "q"),
    ("Regina", "r"),
    ("Spain", "s"),
    ("Toronto", "t"),
    ("US", "u"),
    ("Louisville", "v"),
    ("Iceland", "w"),
    ("Chile", "x"),
    ("Para", "y"),
    ("Romania", "z"),
    ("Macau", "_"),
    ("Armenia", "AM"),
    ("Aus", "AU"),
    ("Azer", "AZ"),
    ("Barb", "BB"),
    ("Dhaka", "BD"),
    ("Bulg", "BG"),
    ("Bahamas", "BS"),
    ("Belize", "BZ"),
    ("Swiss", "CH"),
    ("Cook", "CK"),
    ("PRC", "CN"),
    ("Cyprus", "CY"),
    ("Czech", "CZ"),
    ("Germany", "DE"),
    ("DR", "DO"),
    ("Ecuador", "EC"),
    ("Finland", "FI"),
    ("Fiji", "FJ"),
    ("Falk", "FK"),
    ("Ghana", "GH"),
    ("Guat", "GT"),
    ("Hond", "HN"),
    ("Haiti", "HT"),
    ("Eire", "IE"),
    ("Iraq", "IQ"),
    ("Japan", "JP"),
    ("Kyrgyz", "KG"),
    ("ROK", "KR"),
    ("Latvia", "LV"),
    ("Lux", "LX"),
    ("Moldova", "MD"),
    ("Malta", "MT"),
    ("Mauritius", "MU"),
    ("Namibia", "NA"),
    ("Nic", "NI"),
    ("Norway", "NO"),
    ("Peru", "PE"),
    ("Phil", "PH"),
    ("Pakistan", "PK"),
    ("Sudan", "SD"),
    ("Salv", "SV"),
    ("Tonga", "TO"),
    ("Vanuatu", "VU"),
    ("Detroit", "Dt"),
];

// ---------------------------------------------------------------------------
// AWK helpers: sub / gsub / match+substr, with AWK's 1-based string semantics.
// ---------------------------------------------------------------------------

/// AWK `sub(/re/, repl, &s)`: replace the single leftmost match (literal repl —
/// the script never uses `&` in zishrink). Returns whether it fired.
fn awk_sub(re: &Regex, repl: &str, s: &mut String) -> bool {
    let Some(m) = re.find(s) else { return false };
    let mut out = String::with_capacity(s.len());
    out.push_str(&s[..m.start()]);
    out.push_str(repl);
    out.push_str(&s[m.end()..]);
    *s = out;
    true
}

/// AWK `gsub(/re/, repl, &s)`: replace every (non-overlapping, leftmost) match.
fn awk_gsub(re: &Regex, repl: &str, s: &mut String) {
    *s = re.replace_all(s, regex::NoExpand(repl)).into_owned();
}

/// AWK `match(s, /re/)`: returns `(RSTART, RLENGTH)` (1-based byte start, byte
/// length) of the leftmost match, or `None`. tzdb source is ASCII, so byte
/// positions equal character positions.
fn awk_match(re: &Regex, s: &str) -> Option<(usize, usize)> {
    re.find(s).map(|m| (m.start() + 1, m.end() - m.start()))
}

/// Floor a byte index down to the nearest UTF-8 char boundary (<= `s.len()`).
/// tzdb source is ASCII so this is a no-op there; it only guards hostile,
/// non-ASCII fuzz input from a mid-char slice panic.
fn floor_boundary(s: &str, mut i: usize) -> usize {
    i = i.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// AWK `substr(s, m, n)` — 1-based, at most `n` chars from position `m`, clamped.
fn substr(s: &str, m: i64, n: i64) -> &str {
    let len = s.len() as i64;
    let start = m.max(1);
    let end = (m + n).min(len + 1); // exclusive, 1-based
    if start >= end || start > len {
        return "";
    }
    let s0 = floor_boundary(s, (start - 1) as usize);
    let e0 = floor_boundary(s, (end - 1) as usize);
    &s[s0..e0.max(s0)]
}

/// AWK `substr(s, m)` — 1-based, from position `m` to the end.
fn substr_from(s: &str, m: i64) -> &str {
    let len = s.len() as i64;
    let start = m.max(1);
    if start > len {
        return "";
    }
    &s[floor_boundary(s, (start - 1) as usize)..]
}

struct Re {
    comment: Regex,     // #.*
    ws: Regex,          // [\t ]+
    link: Regex,        // ^Link
    rule: Regex,        // ^Rule
    zone: Regex,        // ^Zone
    asia: Regex,        // [^ ]Asia
    zeros: Regex,       // [: ]0+[0-9]
    colon0: Regex,      // :0[^:]
    mwf: Regex,         // " (last)?(Mon|Wed|Fri)[ <>]"
    stsa: Regex,        // " (last)?(Sun|Tue|Thu|Sat)[ <>]"
    trail_zeros: Regex, // " 0+$"
    daymonth1: Regex,   // [A-Za-z] 1$
    rule_name: Regex,   // ^[^-+0-9]  (a name vs an offset/number)
}

impl Re {
    fn new() -> Self {
        Re {
            comment: Regex::new(r"#.*").unwrap(),
            ws: Regex::new(r"[\t ]+").unwrap(),
            link: Regex::new(r"^Link ").unwrap(),
            rule: Regex::new(r"^Rule ").unwrap(),
            zone: Regex::new(r"^Zone ").unwrap(),
            asia: Regex::new(r"[^ ]Asia ").unwrap(),
            zeros: Regex::new(r"[: ]0+[0-9]").unwrap(),
            colon0: Regex::new(r":0[^:]").unwrap(),
            mwf: Regex::new(r" (last)?(Mon|Wed|Fri)[ <>]").unwrap(),
            stsa: Regex::new(r" (last)?(Sun|Tue|Thu|Sat)[ <>]").unwrap(),
            trail_zeros: Regex::new(r" 0+$").unwrap(),
            daymonth1: Regex::new(r"[A-Za-z] 1$").unwrap(),
            rule_name: Regex::new(r"^[^-+0-9]").unwrap(),
        }
    }
}

// ---------------------------------------------------------------------------
// The transform.
// ---------------------------------------------------------------------------

struct State<'a> {
    re: &'a Re,
    opt: &'a Options,
    gawk: bool, // emulate gawk (PROCINFO["version"] truthy) — the distributed build uses gawk
    rule: HashMap<String, String>, // name -> abbreviation
    used_hashes: HashMap<String, String>, // abbreviation -> name (collision check)
    rule_used: std::collections::HashSet<String>,
    rule_output_line: Vec<String>,
    zonedef: HashMap<String, String>, // zone name -> "\n"-joined lines
    link_output_line: Vec<String>,
    linkdef: HashMap<String, String>, // (vanguard only) linkname -> target
    zonename: String,
    collision: Option<String>,
}

impl<'a> State<'a> {
    fn new(re: &'a Re, opt: &'a Options) -> Self {
        State {
            re,
            opt,
            gawk: true,
            rule: HashMap::new(),
            used_hashes: HashMap::new(),
            rule_used: std::collections::HashSet::new(),
            rule_output_line: Vec::new(),
            zonedef: HashMap::new(),
            link_output_line: Vec::new(),
            linkdef: HashMap::new(),
            zonename: String::new(),
            collision: None,
        }
    }

    // zishrink.awk:11 — record_hash with collision detection.
    fn record_hash(&mut self, n: &str, name: &str) {
        if let Some(prev) = self.used_hashes.get(n) {
            if self.collision.is_none() {
                self.collision = Some(format!("# ! collision: {prev} {name}\n"));
            }
            return;
        }
        self.used_hashes.insert(n.to_string(), name.to_string());
    }

    // zishrink.awk:23 — gen_rule_name: the first two letters, hash-recorded.
    fn gen_rule_name(&mut self, name: &str) -> String {
        let n: String = name.chars().take(2).collect();
        self.record_hash(&n, name);
        n
    }

    // zishrink.awk:33 — prehash_rule_names.
    fn prehash_rule_names(&mut self) {
        for (name, abbr) in RULE_TABLE {
            self.rule.insert(name.to_string(), abbr.to_string());
        }
        // for (name in rule) record_hash(rule[name], name)
        for (name, abbr) in RULE_TABLE {
            self.record_hash(abbr, name);
        }
    }

    // zishrink.awk:164 — process_input_line.
    fn process_input_line(&mut self, original: &str) {
        let mut line = original.to_string();

        // :169  remove comments, normalize spaces, append a trailing space.
        awk_sub(&self.re.comment, "", &mut line);
        line.push(' ');
        awk_gsub(&self.re.ws, " ", &mut line);

        // :174  abbreviate keywords and determine line type.
        let linkline = awk_sub(&self.re.link, "L ", &mut line);
        let ruleline = awk_sub(&self.re.rule, "R ", &mut line);
        let zoneline = awk_sub(&self.re.zone, "Z ", &mut line);

        // :180  FooAsia rules are duplicates of the same rule without "Asia".
        if let Some((rstart, _)) = awk_match(&self.re.asia, &line) {
            if ruleline {
                return;
            }
            line = format!(
                "{}{}",
                substr(&line, 1, rstart as i64),
                substr_from(&line, rstart as i64 + 5)
            );
        }

        // :186  abbreviate times (strip leading zeros, then ":0" minute fields).
        while let Some((rstart, rlen)) = awk_match(&self.re.zeros, &line) {
            line = format!(
                "{}{}",
                substr(&line, 1, rstart as i64),
                substr_from(&line, rstart as i64 + rlen as i64 - 1)
            );
        }
        while let Some((rstart, _)) = awk_match(&self.re.colon0, &line) {
            line = format!(
                "{}{}",
                substr(&line, 1, rstart as i64 - 1),
                substr_from(&line, rstart as i64 + 2)
            );
        }

        // :192  abbreviate weekday names (Mon/Wed/Fri -> 1 letter; Sun/Tue/Thu/Sat -> 2).
        while let Some((rstart, rlen)) = awk_match(&self.re.mwf, &line) {
            let end = rstart as i64 + rlen as i64;
            line = format!(
                "{}{}",
                substr(&line, 1, end - 4),
                substr_from(&line, end - 1)
            );
        }
        while let Some((rstart, rlen)) = awk_match(&self.re.stsa, &line) {
            let end = rstart as i64 + rlen as i64;
            line = format!(
                "{}{}",
                substr(&line, 1, end - 3),
                substr_from(&line, end - 1)
            );
        }

        // :204  abbreviate "max"/"min"/"only" and month names.
        let max_to = if self.opt.dataform == "vanguard" {
            " m "
        } else {
            " ma "
        };
        let min_to = if self.opt.dataform == "vanguard" {
            " m "
        } else {
            " mi "
        };
        line = line.replace(" max ", max_to);
        line = line.replace(" min ", min_to);
        line = line.replace(" only ", " o ");
        line = line.replace(" Jan ", " Ja ");
        line = line.replace(" Feb ", " F ");
        line = line.replace(" Apr ", " Ap ");
        line = line.replace(" Aug ", " Au ");
        line = line.replace(" Sep ", " S ");
        line = line.replace(" Oct ", " O ");
        line = line.replace(" Nov ", " N ");
        line = line.replace(" Dec ", " D ");

        // :216  strip leading/trailing space.
        if let Some(rest) = line.strip_prefix(' ') {
            line = rest.to_string();
        }
        if let Some(rest) = line.strip_suffix(' ') {
            line = rest.to_string();
        }
        // :221  remove unnecessary trailing zero fields.
        awk_sub(&self.re.trail_zeros, "", &mut line);
        // :223  remove unnecessary trailing days-of-month "1".
        if let Some((rstart, _)) = awk_match(&self.re.daymonth1, &line) {
            line = substr(&line, 1, rstart as i64).to_string();
        }
        // :227  remove unnecessary trailing " Ja" (January).
        if let Some(rest) = line.strip_suffix(" Ja") {
            line = rest.to_string();
        }

        // :230  split into fields; record used rule names; save for output.
        let fields: Vec<&str> = line.split(' ').filter(|t| !t.is_empty()).collect();
        let field = |i: usize| -> &str {
            if i >= 1 && i <= fields.len() {
                fields[i - 1]
            } else {
                ""
            }
        };
        // f = zoneline ? 4 : linkline||ruleline ? 0 : 2
        let f = if zoneline {
            4
        } else if linkline || ruleline {
            0
        } else {
            2
        };
        let r = field(f);
        if self.re.rule_name.is_match(r) {
            self.rule_used.insert(r.to_string());
        }

        if zoneline {
            self.zonename = field(2).to_string();
        } else if linkline {
            self.zonename = field(3).to_string();
        } else if ruleline {
            self.zonename = String::new();
        }

        let outline = fields.join(" ");
        if ruleline {
            self.rule_output_line.push(outline);
        } else if linkline {
            if self.opt.dataform == "vanguard" && self.gawk {
                self.linkdef
                    .insert(self.zonename.clone(), field(2).to_string());
            } else {
                self.link_output_line.push(outline);
            }
        } else {
            // zone first line (fresh) or continuation (append with newline).
            let prev = self
                .zonedef
                .get(&self.zonename)
                .cloned()
                .unwrap_or_default();
            let newval = if zoneline {
                outline
            } else {
                format!("{prev}\n{outline}")
            };
            self.zonedef.insert(self.zonename.clone(), newval);
        }
    }

    // zishrink.awk:260 — omit_unused_rules.
    fn omit_unused_rules(&mut self) {
        for line in self.rule_output_line.iter_mut() {
            let name = line.split(' ').nth(1).unwrap_or(""); // field[2]
            if !self.rule_used.contains(name) {
                line.clear();
            }
        }
    }

    // zishrink.awk:270 — abbreviate_rule_names.
    fn abbreviate_rule_names(&mut self) {
        for i in 0..self.rule_output_line.len() {
            let line = &self.rule_output_line[i];
            if line.is_empty() {
                continue;
            }
            let mut fields: Vec<String> = line.split(' ').map(str::to_string).collect();
            if fields.len() >= 2 && self.re.rule_name.is_match(&fields[1]) {
                let name = fields[1].clone();
                let abbr = match self.rule.get(&name) {
                    Some(a) => a.clone(),
                    None => {
                        let a = self.gen_rule_name(&name);
                        self.rule.insert(name.clone(), a.clone());
                        a
                    }
                };
                fields[1] = abbr;
                self.rule_output_line[i] = fields.join(" ");
            }
        }
        // Rewrite the rule references inside each zone definition.
        let names: Vec<String> = self.zonedef.keys().cloned().collect();
        for zonename in names {
            let def = self.zonedef[&zonename].clone();
            let mut newlines: Vec<String> = Vec::new();
            for (j, zl) in def.split('\n').enumerate() {
                let mut fields: Vec<String> = zl.split(' ').map(str::to_string).collect();
                let f = if j == 0 { 4 } else { 2 };
                if f >= 1 && f <= fields.len() {
                    if let Some(abbr) = self.rule.get(&fields[f - 1]) {
                        fields[f - 1] = abbr.clone();
                    }
                }
                newlines.push(fields.join(" "));
            }
            self.zonedef.insert(zonename, newlines.join("\n"));
        }
    }

    // zishrink.awk:306 — output_saved_lines.
    fn output_saved_lines(&self, out: &mut String) {
        for line in &self.rule_output_line {
            if !line.is_empty() {
                out.push_str(line);
                out.push('\n');
            }
        }
        // gawk: zones sorted by name (@ind_str_asc, LC_ALL=C -> byte order).
        let mut zones: Vec<&String> = self.zonedef.keys().collect();
        zones.sort_unstable();
        for z in zones {
            out.push_str(&self.zonedef[z]);
            out.push('\n');
        }
        if !self.link_output_line.is_empty() {
            for line in &self.link_output_line {
                out.push_str(line);
                out.push('\n');
            }
        } else {
            // gawk: links sorted by destination (@val_type_asc).
            let mut links: Vec<(&String, &String)> = self.linkdef.iter().collect();
            links.sort_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(b.0)));
            for (linkname, target) in links {
                out.push_str(&format!("L {target} {linkname}\n"));
            }
        }
    }
}

/// Whether a line is processed (zishrink.awk:380 `/^[\t ]*[^#\t ]/`): after
/// optional leading whitespace it has a non-`#`, non-whitespace character.
fn is_record_line(line: &str) -> bool {
    let t = line.trim_start_matches([' ', '\t']);
    !t.is_empty() && !t.starts_with('#')
}

/// Run the zishrink transform over `input` (a profile such as `main.zi`) and
/// return the compact `tzdata.zi` text.
pub fn shrink(input: &str, opt: &Options) -> String {
    let re = Re::new();
    let mut st = State::new(&re, opt);
    let mut out = String::new();

    // BEGIN: header (version / dataform / redo / ddeps) + prehash table.
    emit_header(&mut out, opt);
    st.prehash_rule_names();

    // Main rule: process every record line, in input order.
    for line in input.split('\n') {
        if is_record_line(line) {
            st.process_input_line(line);
            if let Some(msg) = &st.collision {
                out.push_str(msg);
                return out; // AWK exit 1 — flush what we have.
            }
        }
    }

    // END.
    st.omit_unused_rules();
    st.abbreviate_rule_names();
    if let Some(msg) = &st.collision {
        out.push_str(msg);
        return out;
    }
    st.output_saved_lines(&mut out);
    out
}

// zishrink.awk:331-375 — the BEGIN header.
fn emit_header(out: &mut String, opt: &Options) {
    use std::collections::HashSet;
    let defaults: HashSet<&str> = DEFAULT_DEPS.iter().copied().collect();
    let mut present: HashSet<&str> = HashSet::new();
    let mut ddeps = String::new();
    for dep in opt.deps.split(' ').filter(|d| !d.is_empty()) {
        if defaults.contains(dep) {
            present.insert(dep);
        } else {
            ddeps.push(' ');
            ddeps.push_str(dep);
        }
    }
    // for (d in default_dep) if (count==1) ddeps += " !d"  — declaration order.
    for d in DEFAULT_DEPS {
        if !present.contains(d) {
            ddeps.push_str(" !");
            ddeps.push_str(d);
        }
    }

    out.push_str(&format!("# version {}\n", opt.version));
    if opt.dataform != "main" {
        out.push_str(&format!("# dataform {}\n", opt.dataform));
    }
    if opt.redo != "posix_right" {
        out.push_str(&format!("# redo {}\n", opt.redo));
    }
    if !ddeps.is_empty() {
        out.push_str(&format!("# ddeps{ddeps}\n"));
    }
    out.push_str("# This zic input file is in the public domain.\n");
}

/// Fuzzing-only entry point (behind the `fuzzing` feature). Drives the pure
/// helpers + the full transform with arbitrary fuzzer input.
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_helpers(s: &str) {
    let _ = substr(s, 1, 3);
    let _ = substr_from(s, 2);
    let _ = is_record_line(s);
    let opt = Options::main_2026b_like("fuzz");
    let _ = shrink(s, &opt);
}

#[cfg(kani)]
mod kani_harness {
    use super::*;

    /// `substr(s, m, n)` never panics and never returns a slice outside `s`, for
    /// any small `m`/`n` (including negatives) — the only place zishrink-rs does
    /// 1-based index arithmetic on `&str`.
    #[kani::proof]
    #[kani::unwind(6)]
    fn substr_is_in_bounds() {
        const N: usize = 4;
        let bytes: [u8; N] = kani::any();
        // ASCII-only so every index is a char boundary (tzdb source is ASCII).
        let mut i = 0;
        while i < N {
            kani::assume(bytes[i] < 0x80);
            i += 1;
        }
        let s = core::str::from_utf8(&bytes).unwrap();
        let m: i64 = kani::any();
        let n: i64 = kani::any();
        kani::assume((-4..=8).contains(&m) && (0..=8).contains(&n));
        let r = substr(s, m, n);
        assert!(r.len() <= s.len());
    }
}
