# T1092: ordinary DURATION assignment

- Category: functionality implemented from a measured compatibility gap.
- Scope: macro expansion in ordinary TX assignment RHS only; ordinary selector targets, assignment keys, collection values, direct scalar targets, and unrelated operands are controls/out of scope.
- Baseline source reference: `a30f74d77e94dca6bfcc0a188167cc2775531bb0` (not a PR head).
- Native evidence: artifact `6e5989b0-36a5-4425-9f2f-e715551f0b46`, `duration-assignment-evidence/README.md`, captured from the unmodified public ModSecurity v3.0.17 API. Synthetic fruit labels only; no network traffic or instrumentation.
- Native observation: `%{DURATION}` in `setvar:tx.pear=...` yields text matching `[0-9]+\.[0-9]{6}`; an ordinary later TX rule selects the stored value. Fresh and interleaved transactions remain isolated; samples are not compared for equality. `%{DURATION:pear}` and an unclosed `%{DURATION` fail rule loading. Full raw output and reproduction client/configuration are retained in the cited bounded artifact.
- Implementation: call-scoped reuse of the transaction CPU-clock baseline; clock sampling occurs only as the RHS macro is expanded. Rendered text is stored under the requested TX key. The typed clock error maps to the existing top-level process-clock transaction error.
- Regression: `crates/modsec/tests/duration.rs::duration_macro_assignment_is_visible_to_later_rules_per_transaction`; `crates/modsec/src/state.rs::tests::duration_assignment_preserves_typed_clock_error_without_mutation`.
- Verification to date: see PR checks/comments; implementer tests assert later selection and decimal shape, not equality of nondeterministic samples.
