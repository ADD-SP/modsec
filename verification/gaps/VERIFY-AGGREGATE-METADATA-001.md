# VERIFY-AGGREGATE-METADATA-001

- Category: verification fault; status: fixed, independent confirmation pending.
- Scope: `verification/crs_offline/actual_same_load.py` fixed-client aggregate parsing.
- Discovery: public PR #781 comment 7757022838; detected against fixed main `2f0eca7476c93b32e1e5df33f8033650c38621ee`.
- Observation: numeric/list prefixes with trailing junk, invalid setting domains, and inconsistent group totals could be accepted as parsed observations. A malformed duplicate could also be obscured by a valid copy.
- Regression: `verification/crs_offline/test_actual_same_load.py` tests complete tokens, duplicate labels, setting domains, and phase-sum consistency for both producer formats.
- Reproduction: `cd verification/crs_offline && python3 -m unittest test_actual_same_load.py`; scoped dependent tests: `python -m unittest test_actual_same_load.py test_same_load.py test_adapter.py test_inventory.py test_replay.py` with documented PyYAML 6.0.2 environment.
- Actual retained startup observation: fixed 2165-byte profile, approved native and Rust fixed clients, load-only; observations remain producer-associated in `/tmp/t1500-actual.json`. No transaction or provenance inference was performed.
