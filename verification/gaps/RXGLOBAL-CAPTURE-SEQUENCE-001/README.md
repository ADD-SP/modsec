# RXGLOBAL-CAPTURE-SEQUENCE-001

- Category: semantic difference; FAST task T-2688.
- Status: fixed locally; independent confirmation pending. This is not a closure.
- Discovery revision: `c55a45ed62fbd589c927dbda9f6dbe2d0707fcea`.
- Earlier baseline inspected via authorized T-2685 checkout, verified HEAD
  `5063f4394f583045b6107d2ec508fe14675c446b`. Its
  `RXGLOBAL-TX-PATTERN-001` explicitly excludes captures. The related
  `T674-CAPTURE-001.md` concerns chain-member retention, not repeated global slots.
- Fresh ordinary case: URI `/apple-pear`, operator `@rxGlobal (apple|pear)`,
  `capture`, then a later `TX:2 @streq pear` rule. The pristine reference stores
  `TX:0=apple`, `TX:1=apple`, `TX:2=pear`, `TX:3=pear`. Rust originally omitted
  slots 2 and 3, so the later pass/deny action and its message never happened.
- Root cause: `Regex::captures_global` retained only the first participating
  value of each regex group instead of publishing repeated captures in global
  transaction-slot order. The fix accumulates byte ranges through the existing
  safe iterator. No action dispatch, logging dispatch, public API, dependency,
  unsafe block, or FFI contract changes.
- Evidence: `native.cc`, `native.txt`, `rust.rs`, `rust-before.txt`,
  `rust-after.txt`. Native and Rust probes use identical complete rules,
  ordinary grouped/ungrouped alternatives, `@rx` controls, single/multiple/no
  matches, missing-member count, downstream pass/deny, and ruleset reuse.
  All 32 post-fix rows agree after removing native load/stage success fields.
  Stage success is recorded natively; Rust returns successful typed outcomes.
  Message counts, capture bytes, action counters and intervention are included.
  Rule association is additionally asserted by permanent Rust regressions.
- Reference identity: archive SHA-256
  `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
  `pkg-config --modversion modsecurity` and runtime both report 3.0.17.
- Reproduce native:
  `g++ -std=c++17 verification/gaps/RXGLOBAL-CAPTURE-SEQUENCE-001/native.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2688-native && /tmp/t2688-native`.
  Reproduce Rust probe by temporarily copying `rust.rs` to
  `crates/modsec/examples/t2688_probe.rs`, then
  `cargo run -p modsec --locked --example t2688_probe`; remove that temporary file.
- Permanent regressions: `cargo test -p modsec --locked --test label_semantics rx_global`.
- Bounds: short synthetic words only. No complexity, empty-match behavior,
  optional/nonparticipating groups, security rules, external traffic or stress
  claims. The existing empty-operand regression is preserved, not expanded.
