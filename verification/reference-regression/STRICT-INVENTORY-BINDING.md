# Strict inventory source binding

`inventory_report.py` retains its legacy default. For controlled measured Rust runs, pass `--strict-rust-source-binding`; `report(..., strict_rust_source_binding=True)` is the equivalent API. The path takes `raw_case` from the inventory occurrence and invokes `adapt_rust_batch_strict`, which requires an exact `original_record` match. It does not promote assertions into observations. Missing source cases and mismatched producer rows remain unavailable through the report's existing failure disposition.

This is a supporting Phase 1 integration, not a real-suite report or compatibility claim. It reads only inputs explicitly supplied to the report; this change runs no suite and adds no fixture. Strict invocation requires producer records carrying `original_record`; legacy rows remain legacy and are not relabelled. Missing native evidence remains missing. See §5.5: a confirmed discrepancy must retain its source occurrence, observed outputs, reproduction command and status in the verification gap record.

Suggested local check: `python3 -m unittest verification/reference-regression/test_inventory_report.py verification/reference-regression/test_stage_projection.py`.
