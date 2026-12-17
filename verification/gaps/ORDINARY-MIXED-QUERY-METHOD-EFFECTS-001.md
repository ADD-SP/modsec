# ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001

- Category: semantic difference / regression protection.
- Status: fix implemented; independent paired AFTER evidence pending.
- Scope: ordinary, non-chain, non-`multiMatch` rules containing exactly one literal named `ARGS_GET:<name>` selector and `REQUEST_METHOD`, with and without capture. No other selector family is in scope.
- Discovery: public PR #1059 comment #7799402950 records the reduced mismatch on merged revision `744339cd8fa68411fada54b3e7f713096baa0a3f`. For a matching method and two matching query occurrences, native retained TX count/path/capture reflected all three successful candidates while Rust reflected one query candidate; without capture the native/Rust counts likewise differed. The public comment also distinguishes unchanged single-selector no-capture controls and multiMatch behavior. This is the cited public report, not a newly reproduced BEFORE measurement by this task.
- Root cause: ordinary per-candidate query effect tracking was restricted to a lone query selector, and the TX action scheduler did not replay ordered effects for the mixed named-query/scalar-method selector pair.
- Implementation: narrowly permit the named-query + method pair in ordinary candidate capture/effect handling, and in ordered ordinary TX action replay. Chains and `multiMatch` are excluded; a rule still emits one ordinary retained message.
- Regression: `crates/modsec/tests/multi_match.rs` covers selector order reversal, capture and no-capture effects, successive and final TX values, a later-rule witness, misses, and once-only message retention.
- Checks: see PR report for exact commands and revisions. Do not close until paired AFTER observations from the assigned Designer are integrated, including raw source/input/output provenance and explicit unaffected controls. The author test is not independent evidence.
- §6.4 impact: none identified. The change is safe Rust and introduces no unsafe blocks, unsafe impls, FFI or new dependencies.
