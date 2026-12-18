# T-3029 paired UNIT fixture execution

Executed the existing paired component runners on the pinned upstream ModSecurity v3.0.17 language-test fixtures; this is measured component evidence, not a complete official `make check` claim. The complete run package (commands, source snapshots, stdout/stderr, per-case JSONL observations, summaries and hashes) is `run.tar.gz` alongside this report.

## Results

| Family | Registered positions | executed | held | paired actuals compatible | observed assertion outcomes per side |
|---|---:|---:|---:|---:|---|
| operators | 3,955 / 29 files | 3,943 | 12 | 3,943 | boolean assertions pass 3,943, held 12; capture assertion not declared |
| transformations | 381 / 35 files | 380 | 1 | 380 | expected-output assertions pass 369, fail 11, held 1; upstream `ret` is not asserted by UNIT |

All 11 transformation expectation disagreements are in `phpArgsNames.json`, original zero-based positions 2–12. Both adapters returned the same actual bytes, which differ from the fixture's expected `output`; each side therefore independently fails that output assertion while the paired actual comparison agrees. The rows retain exact inputs, expected and actual hex, per-side assertion status, source path/ordinal and fixture SHA. No expectation was changed. This is an upstream expectation-vs-observation difference, not a paired implementation disagreement.

The 12 operator holds are precisely the existing policy dispositions: 6 `held_security_language_not_authorized` and 6 `held_outside_bounded_ordinary_policy`. They are not dispatched or reinterpreted here; T-3023 owns those held ordinals. The one transformation hold is `transformations/escapeSeqDecode.json`, one position, `unsupported_conversion:indeterminate_upstream_sscanf` (unsafe/undefined source conversion is not guessed). These are all unexecuted positions in these two families. No payloads were generated.

## Reproduction and provenance

From repository root, using inherited Cargo flags and the installed pristine v3.0.17 reference:

```sh
bash verification/unit-replay/reproduce_operators.sh /tmp/t3029/operators
bash verification/unit-replay/reproduce_transformations.sh /tmp/t3029/transformations
```

Both scripts ran their existing adapter test suite before replay. The operator summary binds 29 source files to source snapshot SHA-256 `924da913a8a26666398016cf803b9d547b0af47e4a2156e4505d8604d074b297`; result JSONL SHA-256 `b8aa124551f9185866a044bd347667dba095348ab39ec9276de667793da566f6`. Transformation summary binds inventory SHA-256 `595873d91d7419fa09f2ba1c8f7e5366ae0a389e1ab864d635234796319962db`, source snapshot SHA-256 `d0d54cf9ccda06536cf1e7dae8fff016183f547701418a33f1404641879a039a`, result JSONL SHA-256 `a61942303b6359228e6599da4606d13bad61774edd8508760c8f728beda8928f`.

The run logs record repository HEAD, tool versions, runtime version, commands and checksums. Transformation run additionally byte-compared 836 upstream source files against the pinned archive. Each per-case record distinguishes source expectation/assertion from native and Rust measured values. Synthetic controls and adapter tests are in the run archive. This run does not establish full upstream harness registration, initialization parity for every operator, capture behavior, or compatibility outside these executed component APIs. No production engine source changed; no unsafe/FFI inventory change.
