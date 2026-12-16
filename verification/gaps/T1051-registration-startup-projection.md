# T1051 — Explicit load/startup binding slice

- Status: partial implementation; no suite credit and no compatibility claim.
- Scope: binds explicit caller-supplied load/startup observations to converted producer rows by exact source identity, producer and stage position.
- Evidence: `verification/crs_offline/producer_conversion.py::bind_load_observations`; synthetic end-to-end Python tests consume converted records through `paired_report` (equal/divergent actuals, failed assertions, and missing/duplicate/shifted bindings).
- Constraint: Rust LOAD/STAGE provides no independent ENGINE_STATE witness. It remains absent until separately supplied. Native registration stays native-specific. This binding does not attest authenticity or infer facts from declarations.
- Reproduction: `cd verification/crs_offline && python3 -m unittest test_producer_conversion.py test_paired_report.py`.
- Residual: no actual producer execution, official fixture, real data, suite execution, or independent reference comparison was performed.
