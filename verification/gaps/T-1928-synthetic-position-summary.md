# T-1928 synthetic positional summary

- Category/status: scoped data-only functional increment; not a compatibility gap closure.
- Scope: `verification/reference-regression/synthetic_aggregation.py` reuses `stage_projection.project_pair` and the report's pure `assemble_summary`; it accepts only a retained paired receipt and explicit typed, same-identity, same-stage/transaction/index synthetic positions. Output is tagged `synthetic_data_only` and explicitly denies official compatibility and execution evidence.
- Reproducer: `python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report`
- KAT input: hand-authored synthetic fruit status values apple/apple, apple/banana, and unreliable apple/apple. Actual total: two compared declarations and two measured fields, not three receipt admissions. Identity digest mismatch and stage mismatch reject; unreliable results are unavailable, not false. The original report regression suite remains in the same command.
- Limits: no producer, engine, real scenarios, corpus, suite/stage credit or actual compatibility claim. No inference from receipt to execution. Existing report producer attestations are unchanged.

## Incremental review follow-up (data-only)

- Synthetic stage rows now reject duplicate `(stage, transaction)` keys; selecting an absent/mismatched stage stays unavailable/rejected through the existing projection. Repeated unique stage rows remain position-indexed; a repeated source ordinal accepted under a distinct source index is tested, while an ordinal mismatch against the admitted immutable source identity is rejected.
- Snapshot containers retain explicit object/array tags, preserving empty arrays, empty objects, and pair-shaped arrays distinctly. Caller mutation after capture cannot mutate the retained snapshot. Explicit `intervention: false` compares as a measured false value; an absent intervention remains unavailable.
- Reproducer: from `verification/reference-regression`, run `python3 -m unittest test_synthetic_aggregation test_inventory_report` (23 tests passed); `python3 -m py_compile synthetic_aggregation.py test_synthetic_aggregation.py`; `git diff --check`.
- No producer, actual execution, suite/stage credit, or compatibility claim is involved.
