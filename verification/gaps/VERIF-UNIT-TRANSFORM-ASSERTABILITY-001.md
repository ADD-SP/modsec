# VERIF-UNIT-TRANSFORM-ASSERTABILITY-001

- Category: verification accounting defect.
- Status: implemented; targeted synthetic regression only; no historical data replay.
- Discovered at: integrated main `7670c7976f65dc0c1ff95e026c3526c90822d071`, public #945 comment `7780045106`.
- Scope: transformation source-expectation denominator and paired report projection in `verification/unit-inventory/project_outcomes.py`.
- Finding: `expected_assertion_valid` reflected consistency of echoed producer metadata. Faithful observations therefore changed the declared assertability denominator (2 to 8; minimal source expectation absent, 0 to 1), despite no source change.
- Resolution: source assertionability is derived solely from the captured source case; echoed producer assertion consistency remains independently represented by `producer_assertion_valid`. Authenticated actual output remains separately measured/comparable. Operator projection and its measurement/assertion accounting are unchanged.
- Regression: hand-authored synthetic fruit rows exercise absent and malformed source expectations before/after two reliable observations at `declaration_view`, and both native/Rust stream assembly in `paired_report.report`; they assert stable zero assertable expectations, two valid measurements per side, retained actuals and equal actual comparison.
- Reproduction: `python3 -m unittest verification.unit-inventory.test_project_outcomes verification.unit-inventory.test_paired_report -q`.
- Evidence invalidated: pre-fix transformation `expected_assertion_valid` denominator summaries, including the reported 2→8 and minimal 0→1; recompute those summaries. Historical actual-byte comparisons are not invalidated solely by this accounting correction.
- Limits: synthetic data only; no official fixture, corpus discovery, producer process, real engine, external traffic, compatibility conclusion, suite/stage credit, or acceptance claim.

## Report snapshot aliasing follow-up

The projection and paired-report APIs now deep-copy their returned inert metadata view so caller-owned nested UNIT records cannot mutate retained source expectations after construction. Synthetic tests verify projection and paired-report boundaries, an unchanged control, order/ordinal retention, and absent versus explicit claims. This is not new measurement evidence and invalidates no previously measured producer output; it changes only caller-mutation behavior of in-memory report objects. No real case data or adapter execution was used for this change.
