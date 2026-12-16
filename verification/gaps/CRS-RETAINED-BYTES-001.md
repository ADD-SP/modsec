# CRS-RETAINED-BYTES-001: retained native message bytes omitted

- Category/status: verification tooling omission; addressed by this change, synthetic KAT only.
- Scope: `verification/crs_offline/producer_conversion.py` current native transcript conversion.
- Discovery revision: assignment head `7cf513779aa0f69e68bce2c905dc38de915cdd48`.
- Observation: RETAIN records carried message hex, transaction identity, rule ID and phase, but conversion exposed only the ID projection. Consumers therefore could not inspect supplied retained-message bytes.
- Change: conversion now exposes ordered `stored_messages` while preserving `actual_ordered_ids` and its ID-only judgment. Callback logs remain a separate field. This validates framing/association, not source authenticity or callback/stored equivalence.
- Evidence: `PYTHONPATH=verification/crs_offline python -m unittest test_producer_conversion` (synthetic fruit-label unit tests; no fixtures, corpus or producer execution).
- Limitations: no real native transcript or fixture exercised; no claim of engine compatibility. Rust source details and whether message bytes can be unavailable are not established here.
- Converter-specific KAT case: input contains repeated `RETAIN` positions for the same rule/transaction identity but distinct supplied message hex (including empty and non-UTF-8 decoded bytes); expected output preserves each byte sequence and position, actual output is the ordered `stored_messages` list. Callback records are separately retained. This checks conversion of supplied data only, not producer truth or channel equivalence.

## T-1850 overbroad discovery failures (open)

- Category/status: verification faults; observed scope is known, cause unknown and unresolved.
- Tested revision: `14059cf44c1c15217150f7841041735acead7c43`.
- Command/environment as recorded: `PYTHONPATH=verification/crs_offline /tmp/t1850-venv/bin/python -m unittest discover -s verification/crs_offline -p 'test_*.py'`; temporary venv contained the already-pinned PyYAML 6.0.2 installed as a binary wheel with `--no-deps`. No fuller environment details or tracebacks/error categories were saved.
- Three disclosed failures: `test_engine_stage_kat.StageKatTests.test_real_rust_producer_to_paired_report`; `test_native_runner.NativeRunnerTests.test_replay_to_paired_report_producer_mutation_kats`; `test_static_file_profile_pair.StaticProfilePairTests.test_actual_producers_observe_same_immutable_profile_and_fixture`.
- The discovery ran 148 tests (one skipped); these three failed. This command was overbroad for the assigned scope. The failures are not results for the retained-bytes KAT and receive no suite credit. Available static inspection found the test bodies exercise producer/runner and paired-report paths outside the focused converter KAT; it did not establish why they failed. Runtime cause, whether environmental or behavioral, remains unknown. No tracebacks were retained; none are reconstructed here. The command/tests were not rerun as part of the scoped follow-up.
- This record does not classify the failures as unrelated in runtime, passing, or resolved. Preserve as open verification issues pending appropriately scoped diagnosis.
