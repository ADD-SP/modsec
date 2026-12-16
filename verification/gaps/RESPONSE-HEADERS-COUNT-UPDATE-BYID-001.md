# RESPONSE-HEADERS-COUNT-UPDATE-BYID-001: added total response count target

- Category: compatibility feature / semantic discrepancy.
- Status: implemented; independent native confirmation pending.
- Scope: ordinary `SecRuleUpdateTargetById` adding positive `&RESPONSE_HEADERS` to a supported simple existing selector and comparison. Does not alter preloaded target timing, repeated phase behavior, ByMsg, or generic update policy.
- Discovery: assignment gap #886, public reference #7767060142, Rust base `0a4edc479a111fee9bc0b127197811b139048082`.
- Regression: `crates/modsec/tests/count_addition_prototype.rs` tests independent original/additional candidate matches and misses, empty and fresh transactions, ordered duplicate additions, downstream TX observation, and direct support. `target_update.rs` retains alias rejection tests.
- Rust behavior measured in local tests: existing and added selectors are both evaluated; the count is phase-time and reflects the attached slice length (including zero for attached-empty); repeated count additions are not deduplicated; the tests assert candidate/action ordering and downstream TX results. This is implementation evidence only, not a native comparison.
- Unsupported aliases: `RESPONSE_HEADERS_COUNT` and `&RESPONSE_HEADERS_COUNT` remain rejected; regression asserts structured `LoadErrorKind::Unsupported` for additions.
- Limitations: public native v3.0.17 paired semantic run and independent §5.1 confirmation remain outstanding. Do not infer native duplicate/action ordering from native load acceptance. No security testing, policies, interventions, attack inputs, instrumentation, or live traffic.
