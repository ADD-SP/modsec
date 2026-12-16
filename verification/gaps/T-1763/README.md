# T-1763 paired evidence (author measurements)

This is participating author evidence, not independent verification. See `REPORT.md` / `REPORT.zh-CN.md` for the participating Designer's native environment and scope. The full fixture archive includes the unchanged `native.cpp`, exact physical rule files, ordered `inputs.tsv`, native outputs/replay, provenance, license and source notices. The author rebuilt and reran the native program against the same checked-in `fixtures/exact-public-colon.conf` and `inputs.tsv` consumed by Rust's `include_str!` test, saving outcomes in `author-pair/`.

Commands:

```
verification/gaps/T-1763/author-pair/run-native.sh
cargo test --locked -p modsec --test rule_logdata_colon_copy -- --nocapture
```

The before result was collected with `state.rs` and `evaluate.rs` restored from the task's initial checkout, then the implementation files were restored. Raw command status and output are in `author-pair/rust-exact-public-colon-before.*`. Before, exact colon fixture errors with `State(MissingVariable("absent"))`. After, the exact public hit has `TX.copy = Some([])`; native and Rust both retain/deliver ordered rule records 917419, 917420, 917421, 917422, with empty logdata for the first three and the phase-3 presence witness. Miss cases leave copy absent. The Rust retained, event and observer readbacks are in `author-pair/rust-colon-matrix.stdout`; raw native results per lowercase-colon fixture are under the same directory.

Only benign synthetic fruit labels and `pass,log` actions are used. No external traffic, security-policy scenario, intervention, network, instrumentation or probe was used. Known limits: the author pairing covers these fixtures/calls, not complete ModSecurity semantics or unrelated source revisions. Native callback ordering is reported independently of retained-event order; no cross-channel callback timing claim is made. Uppercase `RULE:LOGDATA` result is separately recorded in `RULE-LOGDATA-SETVAR-TX-001.md` and must not be mistaken for the lowercase alias repair.
