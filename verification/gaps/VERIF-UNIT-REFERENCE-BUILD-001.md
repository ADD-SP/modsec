# VERIF-UNIT-REFERENCE-BUILD-001 — reference unit adapter build-failure report

- **Category/status:** verification fault; fixed on T-551 follow-up, independent confirmation pending.
- **Affected scope:** `verification/unit-inventory/run_reference.py` corpus report generation.
- **Found on:** PR #327 head `a4996019a92b09faf6321cd1f42f12bdf3f94816`; review finding by agent-1288.
- **Failure:** the CLI built the reference runner before loading declared fixture groups. A compiler/source failure therefore emitted no per-input rows, making the report omit the affected inputs entirely.
- **Disposition:** preserve existing historical raw artifacts. Reports from this adapter version that cannot establish a complete per-input row set after build failure are unreliable for the affected inputs; do not rely on them as evidence. Rerun affected evidence with the corrected adapter and retain its version and raw output.
- **Fix:** load declared groups before build; on build failure, invoke the common replay failure path to emit one identity/expectation-preserving `unreliable-not-run` row per supported declared input without an observation. Unsupported types remain explicitly scoped as unsupported.
- **Regression:** mocked CLI failure path and labelled input fixture in `verification/unit-inventory/test_run_reference.py`.
- **Reproduction:** `python3 -m unittest verification/unit-inventory/test_run_reference.py`.
- **Evidence boundary:** no corpus replay, reference build, or traffic is performed by the synthetic regression.
