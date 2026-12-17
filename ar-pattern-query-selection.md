# Pattern selection for named query arguments (FAST)

This note records a bounded compatibility fix for ordinary positive pattern-selected query members. Slash-delimited `ARGS_GET` and `ARGS_POST` selectors now reuse the existing compiled target-list name-matching interface. The change addresses selector matching, including chained selection and subsequent TX/logdata effects; it does not redesign candidate traversal or order, exact-name matching, syntax/error handling, or other selector families.

The public `ARGS_GET:/^basket_/` chain discrepancy and paired before/after observations are recorded in [`verification/gaps/ARGS-GET-NAMED-PATTERN-001.md`](verification/gaps/ARGS-GET-NAMED-PATTERN-001.md), with full source-built evidence, shared fixtures, raw ordered outputs, versions, and reproduction commands in its `evidence/` directory. Participating-designer evidence reports 17/28 matching projected streams before and 24/28 after. The ordinary positive chain/simple effects and required literal/miss/missing and neighboring controls agree. Three candidate-effect variants and pattern-count selection remain documented limitations; no broad compatibility claim is made.

Evidence uses only finite benign synthetic fruit-label pass/log examples. No FFI, unsafe, dependency, production libmodsecurity, security-testing, or external-traffic changes are involved.
