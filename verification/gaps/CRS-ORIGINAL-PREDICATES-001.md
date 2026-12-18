# CRS-ORIGINAL-PREDICATES-001 — original harness channels remain unresolved

- Category/status: verification capability missing; **OPEN / HELD**, partial
  local callback scoring in T-2811. Not an engine counterexample or closure.
- Discovery baseline: `44ccd12406e7d321eedbd58e27714ca4a108b81d`.
- Related: `CRS-HOST-MATERIALIZATION-001.md`; merged #1319/#1329/#1344.
- Source: CRS v4.31.0, commit `af4996c059bb1bdfc269f685b5c816d33027f242`;
  original `REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`, SHA-256
  `b12c087709d7d64b6dbab1ababf71db1ad9693f9b099fdc9f2ec60d3fd0e89cf`.

## Evidence and local outcome

Input artifact `20356060-3652-41a9-86f0-c9c77ddea881`, archive SHA-256
`f4600cd2b3e89b54a5bc2c36d7747e07b290c3d9268d4a58aefbb1773bf12ed2`,
retains #1344's original bytes, local bindings, profile, complete public-client
program/config/version/build evidence, exact MEX1 input and raw paired results.
It is earlier-revision evidence, not a new engine execution on the scorer head.
Only stored observations are consumed; no instrumentation, hook or traffic.

The scorer independently re-ingests/rebinds this artifact. Original test
ordinals 0 (GET `/get`) and 3 (POST `/post`, `test=value`), each stage 0,
have `no_expect_ids: [911100]`. Measured callback IDs are native/Rust `[]` for
GET and `[920180]` for POST. These yield **four conditional callback-channel
predicate passes**, with ordered callback agreement in each local transaction.
They are **zero official assertion passes**: error-log/HTTP harness mapping is
unestablished. All 11 remaining original stages are present and HELD for absent
complete local host bindings. No expectation was changed or deduced from output.

## Remaining cause and protected regression

No trusted version-matched local go-ftw matcher implementation supplies plural
positive AND/OR, regex/text semantics, error-log sink/marker binding or actual
HTTP host status. Public callbacks do not establish an error/audit log sink.
The supplied status and intervention status are not HTTP observations. These
families/conditions remain explicitly HELD; no fabricated channel is accepted.
Canonical scalar status equality has component known-answer tests only; the
stored bridge correctly supplies an unavailable host status.

Permanent controls in `../crs_offline/test_original_predicates.py` preserve
presence/absence, observed-empty/unobserved distinction, ambiguity, malformed
expectations and source/input/transport/transaction/order/phase/process faults.
Source identity, original assertions and raw evidence remain available for
independent re-evaluation. Full official execution, cross-omitted-test state,
unsupported controls and native read receipts are not claimed. This gap must
not be self-closed; independent verification of missing semantics and actual
channels is required before extending official scoring.

Reproduction and bilingual scope: `../crs_offline/ORIGINAL_PREDICATES.md` and
`../crs_offline/ORIGINAL_PREDICATES.zh-CN.md`.

## T-2887: source-backed local sink association (partial, still OPEN)

Baseline `960803a7f41c46230d80b8ed88a07e58c821bc21`; no engine change.
`log_sink_binding.py` binds measured marker-delimited local sink bytes to the
complete paired callback records already validated by `original_predicates`.
The original tagged predicates are retained unchanged. An independent KAT runs
only pinned pristine `CRS_Tests.py` `BackwardsReader` and `get_logs` definitions
on isolated files, without importing/executing its hooks or network code.
The implementation matches its reverse-chronological window selection and
adds fail-closed unique-marker/completeness checks. Missing, duplicated,
changed, reordered and cross-transaction sink records cannot certify absence.

`run_log_sink_kat.py` actually executes the existing public native v3.0.17/Rust
clients on the existing original OPTIONS/HEAD explicit local bindings and
complete unchanged CRS graph. It then performs the explicit local connector's
sink writes/flush/readback, rather than alleging the clients wrote an official
error log. Original test ordinals 1 and 2, stage 0, have `no_expect_ids: [911100]`.
Both callback channels and both measured sink windows are empty: four
conditional local-sink predicate passes. Eleven other original stages remain
held, and **official assertion passes remain zero**. The current workflow's
go-ftw 2.3.0 matcher is absent; the legacy Python window does not establish its
semantics. Actual upstream marker traffic, host HTTP status/defaults, log
formatting/decoration and full official outcomes remain unresolved. Related
T-2889 audits the authoritative host contract; no authority is inferred here.

Reproduction commands, source hash, connector assumptions and withheld scope:
`../crs_offline/LOG_SINK_BINDING.md` and `.zh-CN.md`. No new dependency,
expectation mutation, synthetic replacement rule profile, network traffic or
Gap closure. Keep the complete paired execution and local sink files together;
measurement revision and tool revision are recorded separately in PR evidence.
