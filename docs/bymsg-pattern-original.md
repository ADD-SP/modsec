# SecRuleUpdateTargetByMsg and query name patterns

When an ordinary non-chain `ARGS_GET` rule uses a slash-delimited name selector, adding an exact target with `SecRuleUpdateTargetByMsg` must retain both selectors. The compiler keeps the original compiled selector and appends the added selector at its rule-target position. The regression covers original-only, added-only, both and neither candidate in fresh transactions.

The compatibility evidence and its limits are recorded in [T2193-BYMSG-PATTERN-ORIGINAL-001](../verification/gaps/T2193-BYMSG-PATTERN-ORIGINAL-001.md). The full native/Rust BEFORE artifacts are under `verification/evidence/T2202-BYMSG-PATTERN-ORIGINAL-001/before/`. The paired AFTER measurement is pending; this note does not claim general target-update compatibility.
