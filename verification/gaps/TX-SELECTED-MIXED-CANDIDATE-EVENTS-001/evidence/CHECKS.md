# Check ledger for T-2057 / PR #1009

All Rust commands use locked `Cargo.lock`; no dependency changes. Production evaluator is at `d8cae41c589cbabd4c8ca4abb543a5bda30a27cf`, and the final test/docs checkpoint is `bce839459ee3275e848f7ad82656bffbfd7e03f3` (test/documentation-only commits after d8; production tree unchanged).

| Check | Exact command / revision | Scope and result |
|---|---|---|
| Targeted regression | `cargo test -p modsec --test label_semantics mixed_negated_selection_uses_last_qualifying_candidate_for_messages_and_actions --locked`, d8cae41 | Passed; verifies last qualifying candidate context for static and dynamic operands, actions and later witnesses. |
| Targeted phase regression | `cargo test -p modsec --test label_semantics negated_selected_candidate_predicate_and_actions_run_in_request_body_phase --locked`, test tree later checkpointed at bce8394 | Passed; phase 1 remains quiet, phase 2 event/action/witness order and values asserted, absent and positive-wrong controls asserted. |
| Affected integration binary | `cargo test -p modsec --test label_semantics --locked`, exact tree later checkpointed at bce8394 | 49 passed; includes all three selected-negation tests and existing label semantics tests. |
| Crate tests | `cargo test -p modsec --locked`, d8cae41 production tree | Passed, including crate unit/integration tests and doctests; ran before the later phase-2-only test addition. The updated shared integration binary was rerun separately above. |
| Workspace tests | `cargo test --workspace --locked`, d8cae41 production tree | Passed, including doctests; no failing tests. Ran before later test-only addition; affected integration binary was rerun at the final test tree. |
| Warnings-denied build | `RUSTFLAGS='-D warnings' cargo build -p modsec --locked`, d8cae41 | Passed. |
| Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings`, bce8394 | Passed, including current test targets. |
| Formatting | `cargo +nightly fmt --all -- --check`, bce8394 | Passed. |
| Paired native/Rust | `bash verification/gaps/TX-SELECTED-MIXED-CANDIDATE-EVENTS-001/evidence/reproduce.sh /workspace`, product pre `9a5ce761285a5c3aaa784096008d2a3de7e8cc4e`, post d8cae41 | Source-built Rust and C++ public-API clients; installed unmodified native v3.0.17; 25 fixtures/75 fresh transactions, request-header and empty-body request-body phases. Full outcomes and raw records in `normalized.json`, `results/`, and `summary.txt`. All 25 were repeated after `cargo clean -p modsec` in each isolated target; normalized results matched byte-for-byte. |

The pre-fix phase-two run emitted three extra absent-selector events; post-fix native/Rust phase-two observations agree. No official/CRS suites, audit/deny, coverage, instrumentation or §6.4 Safety review is claimed. No unsafe/FFI/dependency changes; affected §6.4 objects: none identified (see `REPORT.md`).
