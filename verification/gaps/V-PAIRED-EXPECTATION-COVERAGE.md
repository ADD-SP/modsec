# V-PAIRED-EXPECTATION-COVERAGE

- Category: verification-tool gap
- Status: mitigated for reporting; remaining expectation families explicitly unevaluated
- Scope: `verification/crs_offline/paired_report.py` assertion verdicts
- Discovery revision: 82edd4b630c730319e76670b4de60cd4304a8ea7
- Expected: unsupported or mixed original-stage predicates cannot be represented as a full pass.
- Observed: reporter evaluated recognized log-ID predicates and silently ignored other keys, allowing a mixed expectation to produce `pass`.
- Root cause: projection did not expose unevaluated expectation families.
- Evidence: hand-built synthetic controls in `verification/crs_offline/test_paired_report.py`.
- Repair: explicit `not_evaluated` entries and partial verdicts; stage/run is not complete/full-pass.
- Limits: reporter still does not implement a corpus parser or evaluate non-log expectation families. No original corpus or engine behavior was exercised.
- Reproduction: `cd verification/crs_offline && python -m unittest test_paired_report`
