# Measured five-case fruit batch KAT

Run only this explicit KAT:

```sh
python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py
```

It creates only the five ordinary synthetic cases declared by `fruit_batch_ledger.py` in its two source files, passes them through the extractor discovery ledger, and keeps that temporary source root alive. It invokes native `contains` and `lowercase`/`none` producers and the actual Rust operator/transformation adapter on the exact five-case discovery, then calls `paired_report.report`. The empty-input transformation is actually run. KAT controls cover identity-preserving reorder, dropped/missing observation, changed input/observation, an intentionally unrun producer stream that must leave transformations explicitly unavailable, both producers agreeing with one another while disagreeing with expected, and missing expected. Actual observations, the producer assertion-consistency check (whether its pass/fail claim matches its observation and the declared fixture expectation), and actual-versus-fixture agreement are separately retained. The `assertion_consistent_with_observation` field is not the measured result; `observation_agrees_with_fixture` is the measured result compared with expectation. Missing expectations do not erase a trusted actual; expectation status remains explicit. This named KAT does not invoke legacy fruit discovery, a default CLI, workspace suite, or live traffic.

`test_decoder_to_paired_ledger_rejects_repeated_first_frame` uses a synthetic three-operator batch and injects the first valid wire frame three times. It exercises the real native frame decoder, native projection, and paired ledger: repeated frames create ambiguous duplicate response identities, so **none** of the three rows is a reliable measurement (including row zero). Each unavailable row retains raw frame evidence and the ledger counts zero measurements. This differs from a uniquely identified complete sibling alongside an absent or truncated row: the complete sibling remains measurable while the unavailable row does not. See integrated [#819](https://github.com/ADD-SP/modsec/pull/819) and the scoped §5.5 record [VERIFICATION-NATIVE-PROJECTION-001](../gaps/VERIFICATION-NATIVE-PROJECTION-001.md).

`test_decoder_to_paired_ledger_retains_missing_count_and_truncation` uses only two synthetic operator requests and injects empty/missing-count and unterminated output. Each request remains represented as unavailable, raw received bytes are retained when present, and the paired ledger counts zero measurements. A decoder batch error is never converted into a verdict.

Before and after the native producer call, admitted source files are re-read and checked against saved bytes/digests and the discovery inventory. The negative KAT mutates and removes a source and confirms neither is accepted as a measurement.

The producer path also accepts sparse per-file projections: selected cases carry source ordinals rather than compacted request indices. `test_sparse_operator_projection_keeps_original_file_ordinals` places an unsupported JSON row between two synthetic operators and runs both component producers, checking the original ordinals and effective inputs. The older legacy indexed pipeline remains positional and is not retrofitted by this bounded increment.

Both producers preserve supported siblings around one unsupported declared operator. The Rust adapter's exact `not_supported_operator` response and the native runner's ID/input-authenticated `ERROR\tunknown operator` frame are explicit no-result states, never measurements. The native KAT uses immutable source bytes and digest, original ordinals, and the actual local reference producer with synthetic `contains`, unsupported, and `streq` cases. Malformed or other error responses, duplicate IDs, and missing/extra identities still fail closed. The discovery ledger remains the denominator, and this is tool/verification-scope evidence for §5.5, not an engine behavior result.

## Explicit snapshot callable

`fruit_operator_batch.measure(snapshots)` is also callable by local QA with a mapping of synthetic relative names to immutable `bytes`. It creates a fresh temporary aggregate, runs actual declaration discovery/digest binding, and feeds the projected declaration inputs to both existing producers and comparison. Multiple sources, original per-file ordinals, unsupported siblings, actual-vs-expected assertions, and source validation remain in scope. Inputs are limited to local synthetic fruit-labeled operator/transformation JSON; this is not a general runner, corpus execution, security-input test, or coverage claim. The no-argument legacy KAT remains available.

Transformation evidence distinguishes producer output from fixture assertions. The native producer's raw result for the unknown name and Rust's `unsupported_transformation` are retained independently; in the tested unknown-name KAT, native reports an unchanged output while Rust explicitly reports unsupported. Neither side is rewritten to agree with the other. Any valid native `ERROR` is likewise retained as a reason-coded unavailable result, not successful transformed bytes. Missing `output`, an explicitly empty output, and a deliberately incorrect output are separately exercised. The original discovery ledger retains every source position and digest.

Reproduce the real producer path and its sibling/expectation checks with:

```sh
python3 -m unittest verification.unit-inventory.test_fruit_operator_batch
python3 -m py_compile verification/unit-inventory/fruit_operator_batch.py verification/unit-inventory/project_outcomes.py
```
