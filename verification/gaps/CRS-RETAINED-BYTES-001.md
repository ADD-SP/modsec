# CRS-RETAINED-BYTES-001: retained native message bytes omitted

- Category/status: verification tooling omission; addressed by this change, synthetic KAT only.
- Scope: `verification/crs_offline/producer_conversion.py` current native transcript conversion.
- Discovery revision: assignment head `7cf513779aa0f69e68bce2c905dc38de915cdd48`.
- Observation: RETAIN records carried message hex, transaction identity, rule ID and phase, but conversion exposed only the ID projection. Consumers therefore could not inspect supplied retained-message bytes.
- Change: conversion now exposes ordered `stored_messages` while preserving `actual_ordered_ids` and its ID-only judgment. Callback logs remain a separate field. This validates framing/association, not source authenticity or callback/stored equivalence.
- Evidence: `PYTHONPATH=verification/crs_offline python -m unittest test_producer_conversion` (synthetic fruit-label unit tests; no fixtures, corpus or producer execution).
- Limitations: no real native transcript or fixture exercised; no claim of engine compatibility. Rust source details and whether message bytes can be unavailable are not established here.
