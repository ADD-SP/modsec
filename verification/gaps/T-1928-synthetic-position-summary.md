# T-1928 synthetic positional summary

- Category/status: scoped data-only functional increment; not a compatibility gap closure.
- Scope: `verification/reference-regression/synthetic_aggregation.py` reuses `stage_projection.project_pair` and the report's pure `assemble_summary`; it accepts only a retained paired receipt and explicit typed, same-identity, same-stage/transaction/index synthetic positions. Output is tagged `synthetic_data_only` and explicitly denies official compatibility and execution evidence.
- Reproducer: `python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report`
- KAT input: hand-authored synthetic fruit status values apple/apple, apple/banana, and unreliable apple/apple. Actual total: two compared declarations and two measured fields, not three receipt admissions. Identity digest mismatch and stage mismatch reject; unreliable results are unavailable, not false. The original report regression suite remains in the same command.
- Limits: no producer, engine, real scenarios, corpus, suite/stage credit or actual compatibility claim. No inference from receipt to execution. Existing report producer attestations are unchanged.
