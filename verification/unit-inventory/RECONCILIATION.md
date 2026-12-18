# UNIT occurrence reconciliation and current-checkout provenance (T-2844/T-2955)

The T-2844 archived adapter measurements were captured on engine/adapters
`f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`. Later verification-only code binds
each newly produced receipt to the exact checkout recorded by that reproduction
and requires it to equal current `HEAD`; it does not claim that the present
engine is the historical fixed revision. `fixed_engine_revision` is null for
these current-checkout results. No original input or expectation is changed.
[中文](RECONCILIATION.zh-CN.md).

## Reproduction

```sh
bash verification/unit-inventory/reproduce_reconciliation.sh /tmp/unit-accounting
# To recheck previously captured evidence without executing any fixture:
python3 verification/unit-inventory/reconcile.py \
  --operators /tmp/unit-accounting/operators \
  --transformations /tmp/unit-accounting/transformations \
  --output /tmp/unit-accounting/accounting
```

The existing runners retain archive checks, source snapshots, runtime version,
binary linkage, compiler/configuration/allowlisted environment, exact requests,
raw process bytes and assertion outcomes. Everything is local/offline. The
reconciliation tool authenticates source bytes and original ordinals using the
existing strict binders, rebuilds each expected request, reparses captured stdout,
and recomputes assertions/comparisons. It rejects duplicate/orphan identities,
changed originals, request substitution and forged derived observations. Missing
rows remain declared/unavailable. Its KATs cover these controls, shared failed
assertions, immutable retained originals and indeterminate-conversion nonexecution.
At replay time the source-producing checkout must equal current `HEAD`, as
recorded in the reproduction log. Do not reinterpret the older T-2844 numbers as
measurements of a newer engine. A new run on a newer checkout is separately
identified by its own source and producing-revision receipts; no fixed historical
engine equivalence is inferred.

## Archived T-2844 results (historical engine revision above)

| Category | Declared | Paired actual agreement | Paired held | Native assertion pass / fail / held | Rust assertion pass / fail / held |
|---|---:|---:|---:|---:|---:|
| Operators | 3955 | 3939 | 16 | 3943 / 0 / 12 | 3939 / 0 / 16 |
| Transformations | 381 | 380 | 1 | 369 / 11 / 1 | 369 / 11 / 1 |

The one-for-one ledger contains **4336** positions, including exact original
JSON values, digest, ordinal, registration disposition and full execution records
(actuals and original assertion outcomes separately). Its checksum is in
`evidence/T2844/summary.json`; raw/full ledger is archived with the PR evidence.
`residuals.json` retains all 28 non-pass/held positions plus the historical
base64 original now agreeing (29 records). Internal metadata is never a pass:
25 operator `re_groups` values are not parsed/asserted by the original harness;
transformation `ret` is not checked (`TransformationTest::check` compares output).
380 agreeing transformation byte observations therefore include 11 failures of
the original expected output, not 380 assertion passes.

### Exact residual dispositions

* `operators/geoLookup.json#1`: native initialized, evaluated false; Rust rejects
  the original nonempty `TestCase` operand. Public-bridge admission limitation;
  no operand is erased. The original fresh context has no configured database.
* `operators/validateByteRange.json#1,#2,#3`: native initialization fails but
  evaluation still produces an actual; Rust public constructor rejects with no
  post-error component. No Rust boolean is invented.
* `operators/detectSQLi.json#0–2`, `detectXSS.json#0–2`, and `rx.json` /
  `rxGlobal.json` positions `8,11,12`: 12 explicit bounded-policy security-language
  exclusions. Neither side executed them. Exclusion is not completion or pass.
* `transformations/escapeSeqDecode.json#5`: both original input and expected-output
  conversions encounter a nonhexadecimal `\\xga` token; upstream `%3x` leaves
  local `p` uninitialized. Both actuals and comparison remain null; no dispatch,
  arbitrary byte, source modification or instrumentation. This is a reference
  harness defect, not evidence of engine disagreement.
* `transformations/phpArgsNames.json#2–12`: unchanged generic factory fallback
  preserves input on both sides; all 11 original expected outputs fail. These are
  shared reference expectation deviations, not engine disagreements or passes.
* `transformations/base64Decode.json#5`: fresh original/native/Rust output is
  `5465737443617365`; both original assertions pass. The historical NUL discrepancy
  is absent on this fixed SHA. All six base64Decode originals agree. This bounded
  self-test does not close broader Base64 records or substitute for independent
  confirmation. T-2837 addresses other Base64 capability, without duplication here.

Archive-equal `harness-source-audit.json` retains exact loader/check/factory source
text and hashes, including the bad conversion. The original resource-skip branch
in `perform_unit_test` does not return before dispatch: resource metadata is not
proof of nonregistration or nonexecution. No original harness run is claimed.

## Registration and historical headline: unresolved, explicitly not inferred

4336 is the **source occurrence** denominator, authenticated against all 64
original files. It is not a native registration count. The historical headline
4329 has no occurrence receipt here. Their arithmetic delta is seven, but there
is no evidence selecting seven omitted source positions. All 4336 registration
states remain `unknown_no_original_harness_receipt`; no passive receipt is
fabricated from source extraction or component execution. The archive-equal
loader loops every JSON array position and appends it, but parsing also calls
`json2bin`; running that conversion on the known indeterminate original would
not provide reliable deterministic evidence. `countall` is only an option flag,
not a safe discovery-only path. Reconciliation therefore **does not establish
original-harness registration or §2.2/§5.2 completion**. The held capabilities/exclusions remain incomplete. Original executable
registration receipts are not themselves required when a faithful §5.2 adapter
establishes the original assertions and applicable observable results. The old 4329 headline must not replace the source denominator.

## Checks and change inventory

Existing reproduction scripts passed locked offline build and 41 affected Rust
tests, operator/transform Python regressions, real paired KATs and transport fault
controls, all-target Clippy `-D warnings`, and nightly fmt. No dependency changes.
New code is Python accounting/tests plus a shell orchestrator/documentation and
evidence; no production/Rust/FFI/unsafe changes. Reauthentication calls existing
Python adapters with captured-process callbacks, not native or Rust executables.
It reaches only existing local resource authentication. No project-owned unsafe
function/block/impl or its contract/invariants is affected. Broader stage/log/state
compatibility and independent conclusions are not claimed.

## T-2890 follow-up (not closure)

[Selection crosswalk and actual benign receipts](SELECTION.md) now prove the
pristine structural selection of all 4336 source positions without conversion,
and retain original-runner receipts for 13 phpArgsNames originals. Eleven shared
expectation failures are independently visible in the original runner and both
public clients. The historic 4329 identity mapping remains unproven. Missing
internal callbacks or original-runner receipts alone do not require instrumentation.
