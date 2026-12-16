# VERIF-UNIT-OUTPUT-DISPOSITION-001

- Category: verification tooling contract correction.
- Status: implemented; focused local KAT only; no historical observations replayed.
- Discovered at: `573ac7e9d4742f9544e319fa58d7bb81d3fb6be7`.
- Scope: `verification/unit-inventory/project_outcomes.py` transformation projection and paired comparison.
- Finding: the projection coupled a valid measured transformation result to a declared/asserted expected output. This could suppress actual comparability when an expectation was absent, despite both producers providing source-bound measured bytes. Empty expected/output bytes remain valid and distinct from absent bytes. Missing producer measurements remain unavailable.
- Resolution: producer measurement validity controls whether actuals are comparable; expectation applicability is retained separately as `expected_assertion_valid`, and consistency of an applicable producer assertion is retained as `producer_assertion_valid`. This does not reinterpret producer errors or unsupported operations as bytes.
- Regression: `test_missing_expectation_keeps_measured_empty_output_comparable` uses synthetic empty input/output bytes, two complete source-bound producer records, and an absent expected-output field. It asserts both actuals compare equal while assertion applicability remains explicit.
- Verification: `python3 -m unittest verification.unit-inventory.test_paired_report` passed (18 tests). Earlier focused `test_paired_report` + `test_fruit_operator_batch` had one test-authoring KeyError, corrected; `test_paired_report` rerun passed. Separate broader focused run before this change: paired report, fruit operator batch and paired transforms, 44 tests passed at the unchanged pre-edit source revision. No native tool or Rust build claim is made by these Python test results.
- Limitations: no full runner, corpus, historical data replay, inventory refresh, compatibility conclusion, or transformation family expansion. The present test is synthetic/offline and exercises the existing adapter contract only.
