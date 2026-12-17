# Ordinary query-only combined captures (T-2628)

Scope: successful standalone positive phase-1 bare `ARGS` regex capture on query
inputs, without target updates, chains or multiMatch. This is the separate bare
combined residual disclosed in public #1258 comment 7825042065, not its three-name
`ARGS_GET` ordering issue. Assigned baseline: 42cb23b53892ca5715734881baa3b9bfd7291e75.

The first successful range/subject pair previously persisted while singular
context and TX scheduling advanced. The repair retains each successful pair and
publishes the existing grouped winner before actions; existing candidate-major TX
scheduling publishes the corresponding pair before each RHS expansion. Physical
provenance, plural projections, source-name order and scheduler are unchanged.
Forms, keyed/pattern selectors, negation, later-phase producers and argument
substring behavior are not changed. No API, dependency, FFI or unsafe source changes.

## Evidence and reproduction

`effects`, `no-effects`, `carry`, `adjacent`: 11 fresh transactions each, with
identical configurations/inputs on both engines. Includes reversed two keys,
interleaved repeated occurrences, equal values, no hit, empty values, nonmatching
suffix, seeded capture carry, no TX effects and adjacent bare ARGS_GET. `readback`
adds four new lowercase transformed-subject / phase-2 readback transactions.
`*-native.txt` are raw public observations from unmodified installed 3.0.17;
`rust-before.txt` retains the baseline failures; `rust-after.txt` retains fixed
public observations. No normalization. Native assertions use rule logdata; Rust
host readback and state errors are tested under the Rust API contract separately.

Existing confirmed #1258 receipts were reviewed, not repeated; new native runs
cover only this new bare combined increment. There is no universal compatibility,
security or Safety claim. Gap remains pending independent integrated confirmation.

```sh
c++ -std=c++17 verification/bare-query-capture/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2628-native
/tmp/t2628-native --version
pkg-config --modversion modsecurity
for n in effects no-effects carry adjacent; do
  /tmp/t2628-native verification/bare-combined-capture/$n.conf \
    verification/bare-combined-capture/inputs.txt
done
c++ -std=c++17 verification/bare-combined-capture/native-readback.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2628-native-readback
/tmp/t2628-native-readback verification/bare-combined-capture/readback.conf \
  verification/bare-combined-capture/readback-inputs.txt
cargo test --locked -p modsec --test ordinary_macro_setvars bare_combined_capture:: -- --nocapture
```

Native runtime `ModSecurity v3.0.17 (Linux)`, pkg-config `3.0.17`. Source/reference
path is the Appendix A released installation; no instrumentation or modification.
Stable Rust/Cargo 1.100.1; inherited Cargo configuration unchanged. Transactions
are labelled by their URI, share immutable rules only, use a standard Host header,
and contain only inert garden/fruit text and ordinary pass/log actions. No external
traffic, detector/security tests or broad test executions. Separate exact-head
clean locked affected build, explicitly selected ordinary regressions/§2.1,
nightly formatting and all-target Clippy receipts are tracked on the PR.

§6.4: changed capture bytes can indirectly feed later regex/detector operands.
Driver notified for dedicated independent current-head Safety evidence; ordinary
functional QA does not replace it. Direct overlap coordinated with Engineering
owners of literal replay, pattern context, keyed spelling, baseline assertions and
three-key ordering. Their selector/order branches and #1262 assertion are untouched.
