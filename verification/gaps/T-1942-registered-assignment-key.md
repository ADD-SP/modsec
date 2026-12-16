# T-1942 — selected registered collection member in TX assignment

- **Category/status:** bounded FAST capability; implementation and regression present; independent review pending.
- **Scope:** ordinary non-chain TX assignment RHS may resolve one static key of a registered non-TX Variable collection. No chain assignment, dynamic selector, persistent store, native provider claim, or broader selector support.
- **Input:** public Rust registration of synthetic `FRUIT` provider returning exactly `{key: pear, value: plum}`; `SecAction "id:175263,phase:1,pass,setvar:tx.fruit=%{FRUIT:pear},setvar:tx.missing=%{FRUIT:apple}"`.
- **Raw observation:** `tx.fruit` equals bytes `plum`; `tx.missing` equals empty bytes. Related regression with unselected `%{FRUIT}` returns typed `RegisteredAssignmentShapeError` and preserves prior `tx.fruit=apple`. Tests additionally cover no-match lazy calls, per-match provider invocation, failure atomicity, byte-preserving provider values and fresh transactions.
- **Sources:** `crates/modsec/tests/registered_variable_logdata.rs` (`assignment_prototype`); docs `docs/registered-variable-assignments.md` and `.zh-CN.md`.
- **Commands:** `cargo test -p modsec --test registered_variable_logdata --locked`; `cargo test -p modsec --lib --locked`; `cargo clippy -p modsec --all-targets --locked -- -D warnings`; `cargo +nightly fmt --all -- --check`.
- **Limitations:** self-tests only, no native differential run. No project-authored unsafe or FFI changes; affected §6.4 object set is empty.
