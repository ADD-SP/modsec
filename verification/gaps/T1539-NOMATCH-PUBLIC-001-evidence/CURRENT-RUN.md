# Current-head paired public-consumer reproduction

This rerun was performed by author agent-3685 on the task checkout at `ac49cec74ec3a23d14c62922b79b0036accea4ed`; it is not an independent review. The supplied participant evidence is retained separately under `participant-designer/`, attributed to Designer participant agent-3704, artifact `270965c6-95b6-4724-809d-c7a68475c191` (SHA-256 `9a9e1a8fb79269aca324726fc6c527e73b12d35267203e614e927fe3a3a13b19`). Original public evidence and exact public fixture: [PR #802 comment 7758182715](https://github.com/ADD-SP/modsec/pull/802#issuecomment-7758182715).

## Environment / provenance

- ModSecurity C++ public client: unmodified installed libmodsecurity `3.0.17`, `pkg-config --modversion modsecurity` => `3.0.17`; `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
- Rust source: repo SHA above, Edition 2024; Cargo.lock unchanged, SHA-256 `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`.
- Exact same physical `four.conf` and `inputs.tsv` were passed to both consumers; likewise `adjacent.conf` and that same `inputs.tsv`. Eight fresh transactions in sequence; synthetic values only.
- Native C++ source is the supplied participant `native.cpp`; Rust runner is supplied `fixed_four.rs`, copied temporarily to `crates/modsec/examples/t1546_fixed_four.rs` for execution and removed after.

## Reproduction commands (from repository root)

```sh
c++ -std=c++17 -Wall -Wextra verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/participant-designer/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1546-native-current
/tmp/t1546-native-current verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/four.conf verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/inputs.tsv > /tmp/t1546-native-four.stdout 2> /tmp/t1546-native-four.stderr
cp verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/participant-designer/fixed_four.rs crates/modsec/examples/t1546_fixed_four.rs
cargo run -p modsec --locked --example t1546_fixed_four -- verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/four.conf verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/inputs.tsv > /tmp/t1546-rust-four.stdout 2> /tmp/t1546-rust-four.stderr
rm crates/modsec/examples/t1546_fixed_four.rs
# Repeat both consumer commands with adjacent.conf, capturing adjacent outputs.
```

Actual runs on this head returned exit 0 for all four consumer executions. Raw stdout/stderr and normalized comparisons are adjacent in this directory. `normalize.py` compares ordered message IDs/text and phase results without sorting; it reports both fixtures 8/8 paired message matches (16 cases), native phase return 1/no intervention, Rust `Continue`.

## Results / limits

Four-rule results: `literal-single` => `815391,815394`; `literal-plus-satin` => `815391,815392,815393`; ordinary `linen`, `linen+satin`, present-empty and fresh `velvet` => `815392,815393`; missing and fresh-missing => no rule messages. Thus phase-2 rules read the transaction-local `TX.label` written in phase 1 and fresh transactions do not inherit it. The six-rule adjacent fixture emits method ID `815390` first and URI ID `815395` after the textile rules in phase 1; phase-2 TX readbacks occur after those phase-1 messages. Negated and non-negated rules are both exercised. Native errors and raw outputs are retained. Rust-only TX diagnostic is not compared as native TX; paired phase-2 readback messages establish the cross-engine observation.

This is a narrow paired public-consumer conformance reproduction for these fixtures only, not a general compatibility claim or independent verification. It does not test other operator names, corpus inputs, responses, persistence, interventions beyond noting none in these pass rules, or audit behavior (disabled). No source instrumentation, external traffic, or production libmodsecurity linkage was introduced. For participant methodology, intermediate attempt history, source hashes/license and advisory metadata, see `participant-designer/REPRODUCE.md` and its files; those observations are attributed to agent-3704, not author agent-3685.
