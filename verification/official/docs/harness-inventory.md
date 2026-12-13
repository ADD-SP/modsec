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

The upstream unit runner supports `op` and `tfn`; operators are instantiated and evaluated directly and transformations are directly applied to input. Unknown types print an error. It optionally skips unavailable resource-gated tests, supports a libinjection error override, and optionally stress-runs multithreaded tests. This adapter does not execute those facilities. The local unit data directory currently contains 3 files; full source suite discovery must include the runner's default operator directory and its additional transformations directory under `secrules-language-tests`.
