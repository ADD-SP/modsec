# SKIP-AFTER-RULE-DEBUG-001

- Category: missing functionality (bounded debug observation); T-2679.
- Status: repaired within declared scope; independent confirmation pending, not closed.
- Discovery: `194a6a9220123d562d50b0b95897dc3f5bf896ce`, after #1282.
- Related: ORDINARY-OPERATOR-DISPATCH-DEBUG-001, FLOW-001.
- Evidence: `verification/skip-after-debug/README.md`, complete rule input,
  fresh public clients and native/before/after raw records in that directory.
- Regression: `message_logging::skip_after_debug` (shared integration target).

Pristine Appendix A v3.0.17 emits entry and actual predicate outcome for a
reached skipAfter-bearing method rule. Rust omitted both because the general
ordinary rule debug whitelist admitted only Pass/SetVar actions. Actual rule
execution, jumps, retained messages and phase outcomes were already correct
in this bounded case. Four fresh GET/POST/HEAD/GET transactions distinguish
matched/missed reached rules, a skip-bearing rule not reached by a preceding
jump, skipped controls, and surrounding controls. The comparator requires
44 ordered records and preserves 10 retained messages and all phase results;
raw pre-fix evidence is permanent, not replaced by an assertion of parity.

The repair admits SkipAfter alongside Pass/SetVar in the general live debug
classification. Existing condition entry and completion paths are reused;
no predicate/operator is evaluated again, no marker text is inspected, and
no marker/value text is retained in the new records. Runtime filtering and
jumps still happen before entry; errors still have no fabricated completion.
The change also permits the existing outcome/removal debug subset for such
non-chain/non-multiMatch rules. Entry selectors remain single METHOD/URI,
elementary literal TX without added targets, and single whole-TX projection.

Remaining coverage: native differential evidence is phase-1-only; Rust tests
exercise phases 1–5 and absent markers, but do not establish native parity for
those variants. No complete debug wording/value trace, skip-action/marker
trace, arbitrary action/selector/chain/multiMatch parity, or cross-file callback
chronology is claimed. Other §5.5 gaps remain unchanged. No dependencies,
unsafe/FFI call arguments, lifetimes, bounds, contracts or wrapper invariants
change. Independent confirmation must remain separately attributable.
