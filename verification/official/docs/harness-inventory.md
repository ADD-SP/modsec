# ModSecurity 3.0.17 official test harness inventory

Source inspected: `/opt/modsecurity-3.0.17/test` in the supplied image. The checked-in test data is JSON under `test/test-cases/{regression,unit}` (and operator/transformation categories). File counts are inventory only; no test is presumed executed by this adapter.

## Regression data

`test/regression/regression_test.cc` parses each test object and recognizes its `expected` object (see `update_expected_from_yajl_node`). Preserve the complete original file bytes and each object, including unknown and duplicate JSON members: a conventional map-based JSON parse loses duplicate member semantics. The authoritative adapter must retain ordered key/value pairs and attach opaque file/object identities as metadata only. Do not reduce the expected object to a single pass/fail bit. A case rejected at rule load still has its expected assertions and must be reported as pending/unobserved where applicable.

Each regression scenario must be represented as a complete v1 `rules` input and ordered transaction list. The test harness's implicit configuration, rule assembly, phase calls, and expected assertions need to be translated explicitly; unsupported configurations or observations are pending, never silently skipped. Keep the original fixture alongside the generated transport record.

## Unit data

`test/unit/unit_test.cc` accepts per-object `type`, `name`, `input`, optional `param`, `resource`, `capture`, `libinjection_override`, `ret`, and `output`. The source's `json2bin` conversion applies `\xHH` and `\uHHHH` sequences to both `input` and `output`; comparisons are exact output-string comparisons plus integer `ret`, not text-normalized comparisons. Unit tests are not all rule tests: operators and transformations require a dedicated unit invocation protocol so behavior is tested without introducing a SecRule. Preserve both source JSON bytes and decoded expected/output byte sequences.

The test printer reports discrepancies for `ret` and `output`; fields such as `capture` and `resource` affect particular unit types and must be represented in each assertion ledger even when the transport cannot observe them. Those assertions are explicitly pending, not passed.

## Reporting contract

For each original assertion, record source test identity, assertion path, original expected value, reference observed value, implementation observed value, each side's assertion result, and compatibility conclusion independently. Internal-only assertions are marked `internal_only`; missing observations are `pending`. Test pass/fail and cross-implementation compatibility are separate dimensions. Never infer compatibility merely because both sides failed an upstream expected assertion.

No regression/unit files are modified by this project. Harness commands are offline and use only the local reference installation and synthetic in-process inputs.

## Unit adapter protocol

Run `official-adapter --unit FILE...` to emit one v1 record per object. It keeps operator/transformation invocation separate from SecRule using `unit.mode`, `name`, `param`, raw decoded byte arrays for input, resource/capture/libinjection metadata, and the complete original source/test. `\xHH` and `\uHHHH` are decoded as the upstream `json2bin` does: one low-byte character, not UTF-8 Unicode encoding. Expected return, output bytes and capture are independent ledger assertions. Direct observations remain pending until an authorized runner supplies per-side results. Resource-gated behavior and unsupported unit types must be surfaced by the runner as pending; never drop cases.

The upstream unit runner supports `op` and `tfn`; operators are instantiated and evaluated directly and transformations are directly applied to input. The reference runner is built independently against the installed public library and invoked as `official-adapter --reference-unit EXECUTABLE [UPSTREAM_TEST_DIRECTORY]`. Set the working directory to `/opt/modsecurity-3.0.17/test` when running official cases: `pmFromFile` parameters are relative paths rooted there. This directory is applied to every executor start/restart, leaving test inputs unchanged. It accepts one unit JSON record per stdin line and emits one enriched record per line; the probe (`lowercase` with bytes `[65,0,66]`) returned `[97,0,98]`, demonstrating an executed transformation rather than an imported expectation. Build in the supplied image with:

The separate candidate-side scratch adapter is `src/candidate_unit.rs`; compile it as a standalone binary against the authorized external candidate workspace, never by adding the engine as a dependency of this workspace. It reads imported unit records from JSONL and emits `{case,side,observation}` records that feed directly to `official-adapter --ingest`. The invocation uses the record's `unit` object (`mode,name,param,input.bytes,resources,flags,capture,invoke`) and invokes public builtins directly, without routing through SecRule. A real local probe can be run as:

```sh
official-adapter --unit /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/transformations/lowercase.json |
  candidate-unit | official-adapter --ingest
```

Candidate coverage is intentionally bounded by the supplied public API. Resource-dependent invocations and test-only libinjection overrides produce `unsupported` observations with missing assertions left pending. Captured operator output is not fabricated; the operator return can be observed while its output assertion remains pending. Each observation carries provenance and capability flags. Do not treat these outcomes as skips or passes.

The persistent reference executor has a finite per-request response deadline, records the failed row before attempting recovery, and caps restarts at three for one batch. Only write/read failures, child death, malformed transport response, and timeout are restart-eligible; invalid input, unsupported mode, and ledger ingestion failures retain their own status and do not restart the process.

```sh
g++ -std=c++17 -I/opt/modsecurity-3.0.17 -I/opt/modsecurity-3.0.17/others \
  -I/usr/local/include verification/official/unit_reference.cpp \
  -L/usr/local/lib -lmodsecurity -o /tmp/unit_reference
```

Unknown types print an error. It optionally skips unavailable resource-gated tests, supports a libinjection error override, and optionally stress-runs multithreaded tests. This adapter surfaces unsupported types and resource metadata; resource-gated cases require a configured invocation, rather than being represented as successful execution. The full suite includes all 64 JSON files under `secrules-language-tests`: 3,955 operator and 381 transformation cases (4,336 total). The adapter accepts a directory and recursively imports every JSON file, emitting one record per test object; errors are reported to stderr and do not silently become skipped records.

## Local inventory and harness details

A fresh filesystem count in this image (`find /opt/modsecurity-3.0.17/test/test-cases -type f -name '*.json'`) reports 305 JSON files. Category parent counts: 198 regression, 3 unit, 29 operators and 35 transformations; the remaining files are auxiliary test data. This is a discovered inventory, not a claim that all tests were executed. Operator/transformation fixtures live below `secrules-language-tests/{operators,transformations}` and are separate from the three files in `unit`.

Inspection of `regression_test.cc` confirms default HTTP code 200, rules concatenated with newline, request/response bodies concatenated for the main body plus retained as individual lines, and recognized expected fields `audit_log`, `debug_log`, `error_log`, `http_code`, `redirect_url`, and `parser_error`. This adapter retains the complete expected object, including unknown fields, but unknown keys are not necessarily harness assertions. The C++ unit loader explicitly converts escaped byte sequences in input and output, defaults capture to zero and skipped to false, and compares return/output. Resource availability can cause upstream skips; this adapter performs no such skip and leaves resource-dependent outcomes pending. The adapter does not execute tests or produce per-side outcomes.

## Export size and dependency evidence

Each emitted object references the untouched fixture by `original.source_ref` and records its byte length, rather than embedding the complete source file once per test. The parsed original object is still retained in ordered key/value-pair form (including duplicate members), as are the complete expected members. Keep the referenced official checkout unchanged and archive it with exported records; the source file is the byte-exact raw archive. This avoids multiplying large test fixtures by every case while retaining reproducibility.

Importer accounting on the supplied checkout: `cargo run --quiet --manifest-path verification/official/Cargo.toml -- /opt/modsecurity-3.0.17/test/test-cases/regression` emitted 780 records from the complete 198-file regression tree; `--unit .../secrules-language-tests` emitted 4,336 records from all 64 language-test JSON files. No outcomes were executed: all ledger observations remain pending.

### Candidate unit pipeline

`scripts/run-candidate-unit ENGINE_WORKSPACE OFFICIAL_TEST_ROOT` builds the external candidate workspace with its own `--locked` manifest, builds a scratch-side candidate unit executable with the independently pinned `candidate-unit.Cargo.lock`, imports every language-test JSON case, runs the candidate, and ingests its observations into per-case ledgers. The script does not modify either source tree. Example: `verification/official/scripts/run-candidate-unit /tmp/engine /opt/modsecurity-3.0.17/test/test-cases`.

On the supplied candidate fixture, this pipeline produced 4,336 imported cases, 4,336 candidate observations, and 4,336 ingested outcomes (all marked `observed`; that status records that the adapter returned observations, not that official assertions passed). The official regression importer separately emitted 780 records from the regression corpus. Candidate unit-runner lock dependencies were checked against the crates.io version API `created_at` metadata: 80 registry packages were inspected and all exceeded the 336-hour age threshold at check time. This applies to the candidate adapter lock, not the unrelated candidate engine lock. Unit pipeline execution does not itself compare reference-vs-candidate results, and resource-dependent / unsupported semantics remain individually pending in the ledger.

Locked crate versions were checked against the `pubtime` field in the crates.io sparse index (`https://index.crates.io/`) on 2026-12-13 UTC. `itoa 0.4.8` (2021-08-22), `ryu 0.2.8` (2019-05-02), `serde 1.0.152` (2022-12-26), and `serde_json 1.0.28` (2018-09-19) all exceed the 336-hour minimum. `cargo audit --file verification/official/Cargo.lock` reported no advisory findings; `cargo deny check` passes advisories, bans, licenses and sources. The private adapter package has `publish = false`; no advisories are ignored. `serde_json` is pinned to the old release per the project constraint.

Dependency eligibility correction (2026-12-14): the prior candidate runner lockfiles contained `getrandom 0.4.4`, published 2026-12-07 06:38:24 UTC. Its age was only 163.81 hours at introduction (commit `94bff63d9`), so it did **not** meet the 336-hour requirement; the earlier general age statement did not make this version eligible. Both candidate runner lockfiles now pin `getrandom 0.4.3` and its compatible `r-efi 6.0.0` instead. The precise update changed no other packages. This correction is remediation, not a waiver. The changed versions' sparse-index checksums are recorded in their lockfiles; publication-age evidence must be checked against the authoritative sparse index when validating this lock revision.
