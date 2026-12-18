# TX-LITERAL-SIGNED-SUFFIX-001 — literal TX destination rejected at execution

- Category: semantic difference.
- Status: author repair complete; independent confirmation pending. Not closed.
- Found at: `c55a45ed62fbd589c927dbda9f6dbe2d0707fcea`, after #1283.
- Related: [TX-ASSIGNMENT-ESCAPED-EQUALS-001](TX-ASSIGNMENT-ESCAPED-EQUALS-001.md); distinct from numeric SecAction continuation framing.
- Scope: ordinary literal TX destinations ending in signed-looking `+2` / `-3` after an escaped leading equals, in SecAction or standalone GET SecRule. Bare and whole-argument quoted forms. Benign isolated garden words only.

The first action of the checked-in reproducer, `setvar:TX.sprig=\=+2`, suffices to expose the difference. Both engines accept. Pristine native v3.0.17 writes literal member `sprig=\=+2` with value `1`, leaves `sprig` absent and continues later actions. Baseline Rust fails phase 1 with `State(InvalidName("sprig=\\=+2"))`; counter and leaf are absent and later phase calls report the earlier failure. The corresponding `-3` destination agrees already. No regression-introduction attribution is made.

Root cause: #1283's generated operation framing correctly consumes the escaped equals into the destination, but the separate rule-only TX name normalizer excludes `+`. The safe rule-language normalizer now admits plus signs consistently for writes, references and deletion. The generated separator still distinguishes literal destination bytes from a real relative operation; strict identifier-only host APIs are unchanged. No fixture-specific labels, IDs or expected values occur in production code; no dependency change.

Permanent grouped regression: `ordinary_macro_setvars::ordinary_setvar::setvar_assignment_equals::signed_looking_literal_destinations_preserve_state_and_action_continuation`. It covers normal/boundary behavior, same-phase assigned value 9 then arithmetic +2, deletion, recreation via -3, ordinary counter arithmetic, five phases, later logs/actions, fresh GET/POST/GET and unmatched SecRule. Typed errors from host get/set/remove are asserted. Existing invalid-equals and escape rejection tests remain unchanged.

Author public API comparison on production/test tree `54883eb7e0264796621696dc44c9dfc9651ee32a`: 8/8 complete configuration projections agree twice, 24 paired fresh transactions and 120 phase snapshots per run. Acceptance, phase continuation, member presence/bytes, ordered retained rule ID/message/logdata are compared. All four baseline plus cases differ; four minus controls agree. `TX-LITERAL-SIGNED-SUFFIX-001/` retains the complete representative physical input and baseline/native/repaired projected output. The full reproducibility artifact (recorded in PR) retains both consumers, all fixtures/raw outputs, native provenance, commands and logs. Appendix A archive digest matches; 1451 present released C/C++/parser source files match; installed/build-tree library hashes agree; pkg-config/runtime identify 3.0.17. No instrumentation.

No claim for chains, generalized name punctuation, defaults/updates, providers, intervention/audit serialization, official suites, random acceptance or final compatibility. Baseline evidence, repaired evidence and independent confirmation are distinct obligations; the last remains pending.

§6.4 applicability: safe rule-only string normalization and safe public-API tests only. No new/modified/indirectly affected unsafe function/method/block/impl, FFI wrapper, safety contract, generic bound, lifetime or dependency invariant identified. Existing byte slices/owned TX storage and detector wrappers retain their invariants; detector calls are unchanged. This is an applicability inventory, not safety clearance. Exact-head inventory and separate build/test/Clippy/format outcomes are posted in the PR.

## Author check ledger

Commands use inherited Cargo settings on production/test revision `54883eb7e0264796621696dc44c9dfc9651ee32a`; subsequent commits change evidence only.

- Clean build: `cargo build -p modsec --lib --locked -v`, clean=true scratch without preheat/shared sccache, passed (stable rustc includes inherited `-D warnings`).
- Tests: `cargo test -p modsec --test ordinary_macro_setvars --locked`: 112 passed. `cargo test -p modsec --lib --locked state::`: 19 passed; `action_list::`: 13 passed.
- Tests: `cargo test -p modsec --test phase1 --locked`: **112 passed, 1 failed**, existing `regex_runtime_errors_are_typed_and_sticky`. The §2.1 `three_independent_transactions` passed. The full target was broader than this ordinary-only assignment; the unrelated failing fixture was not inspected, changed or rerun. This is not a full phase1 pass, nor a blanket baseline exclusion claim. The change is limited to rule-only TX name acceptance and does not alter phase1.rs, regex execution or error handling.
- Clippy: `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- Format: `cargo +nightly fmt --all -- --check`: passed.
- Native functional/source evidence: artifact `5a26cd96-252e-4fb0-ba4c-2f769ed8d3fd`, SHA-256 `d6f623b1d9feee1f77a5fbe32df13b14659c4402ae31a46eddb8e07834f01f8a`. Checks job `job-0000000000004729` retains separate step outcomes in artifact `cf93781c-b74e-4adb-a905-142f374314c7`, SHA-256 `4c00469b6bb9327d482a3e29179099d02a79c48c5dc137d9284e0870a045ba54`.

No broad workspace, official corpus, random, coverage or Safety acceptance run is claimed. The single new grouped test failed before the fix with the reproduced InvalidName and passed after it; no assertion was weakened. Early temporary native-client compilation errors were corrected before collecting native results.
