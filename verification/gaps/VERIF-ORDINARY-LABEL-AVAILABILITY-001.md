# VERIF-ORDINARY-LABEL-AVAILABILITY-001

- Category: verification-tool defect
- Status: fix proposed in PR #1035; independent review and merge pending
- Scope: fixed ordinary-label report's observed rule association and label-channel availability
- First recorded at: `99ee4d2a4c18c14f9e5a295fe93281b1b22edf0b`
- Expected: only positively supplied observations participate in typed comparison; missing/null/malformed/unavailable labels are not measured equal, and a measured empty ledger remains distinguishable from no ledger.
- Observed: the pre-fix report path did not retain observed rule identity and supplied optional label observations consistently; GET labels could not be interpreted as a measured empty ledger. A follow-up review found that two message records with matching labels but no observed `rule_id` could still compare equal.
- Evidence: `verification/reference-regression/ordinary-labels/evidence/t2112-supplied-observation-design.md`; direct and full-report synthetic KATs in `test_stage_projection.py` and `ordinary-labels/test_named_pair.py`.
- Root cause: stage projection did not carry selected observed ID; optional batch-label fields and their availability semantics were not fully represented through the ordinary report path.
- Fix: PR #1035 carries observed IDs/optional supplied channels, distinguishes unavailable from empty, and retains sibling GET observations. Complete message records without an observed rule association are invalid/unavailable, not equal. Tests assert changed and missing IDs, ordering/repeats, null/missing/malformed and unavailable channels, sibling isolation and summary coverage.
- Boundary: fixed synthetic in-memory observations only. No engine/native execution, corpus, suite, compatibility, or admission credit.
- Independent verification: pending.
