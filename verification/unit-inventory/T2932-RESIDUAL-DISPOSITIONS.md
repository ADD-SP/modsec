# T-2932 UNIT residual disposition and registration bridge

Evidence path verification: the linked JSON is tracked in the PR tree at
`verification/unit-inventory/evidence/T2844/residuals.json` (Git blob
`aafa275956cadf528463d3f20f55df52db8def00`, SHA-256
`18ec77507654afa9dc942ffe0795207fcc35a3a22f9b08d816ecd73b8771fe27`).

This note makes the 28 positions that were residual at the T-2844 cutoff
individually addressable. [`evidence/T2844/residuals.json`](evidence/T2844/residuals.json) remains the primary
machine-readable record: its `source`, `ordinal`, `source_sha256`, original
`source_case`, `classification`, conversion/execution state, each side's raw
process bytes, actual bytes and original assertion outcomes are authoritative.
No original source or expected value is changed here.

| Source positions | Disposition (applies separately to every listed ordinal) |
|---|---|
| `operators/detectSQLi.json` #0, #1, #2 | `explicit_scope_exclusion_not_executed`; unsupported security-language cases; both execution records explicitly held, not passes. |
| `operators/detectXSS.json` #0, #1, #2 | Same explicit security-language exclusion; no execution/pass claim. |
| `operators/rx.json` #8, #11, #12 | Same explicit bounded-policy exclusion; no execution/pass claim. |
| `operators/rxGlobal.json` #8, #11, #12 | Same explicit bounded-policy exclusion; no execution/pass claim. |
| `operators/geoLookup.json` #1 | Historical T-2844 evidence classified this as `public_adapter_capability_limitation`. A focused current paired execution now represents and forwards the original `TestCase` operand unchanged: native and Rust both initialize successfully and observe `false` (compatible; original assertion passes on both). See [`evidence/T2963/geoLookup-ordinal-1.json`](evidence/T2963/geoLookup-ordinal-1.json). This updates current component-observation availability only; it does not establish original UNIT registration or alter the historical T-2844 record. |
| `operators/validateByteRange.json` #1, #2, #3 | `public_adapter_capability_limitation`; native initialization failure followed by observed evaluation is retained; Rust constructor rejects and has no post-error component. These are not Rust boolean results. |
| `transformations/escapeSeqDecode.json` #5 | `reference_harness_indeterminate_conversion`; input and expected conversion are indeterminate due to the original `%3x` conversion of `\\xga`; neither side executes and no actual/comparison is inferred. |
| `transformations/phpArgsNames.json` #2–#12 | `shared_reference_expectation_deviation`; both adapters execute unchanged factory fallback and preserve input; each original expected-output assertion fails on both. The failures are not passes and are not native/Rust disagreement. |

The historical `base64Decode.json` #5 record is deliberately not one of these
28: it was an additional historical residual, and the fixed-SHA rerun observes
agreement. It remains in the full 29-record `residuals.json` history.

## Registration/count bridge status

The verified source-occurrence inventory is 4336 (3955 operator plus 381
transformation array positions, bound to source bytes and ordinals). This does
not establish original-runner registration. The archived `unit.cc` shows array
loading and append behavior, but is not a per-occurrence runtime receipt; the
resource skip does not establish non-dispatch. Existing source selection
crosswalk evidence also authenticates 4336 static selected positions, while
T-2890's direct original-runner capture is limited to 13 `phpArgsNames` cases.

The historical 4329 headline cannot be mapped to identities: there is no
authenticated historical command, source manifest, or per-occurrence output
for it. The seven difference is arithmetic only, not evidence of seven omitted
registrations. Thus registration remains `unknown_no_original_harness_receipt`
for positions without a receipt. No occurrence is fabricated or dropped.
This discrepancy and absent receipts remain an explicit verification blocker;
the 4336-entry component ledger and the above per-case outcomes are not a claim
that the original UNIT executable ran all cases or that §5.2 is complete.

## Reproduction and known limits

Reproduce the newly paired GeoLookup row only (not the upstream UNIT runner):

```sh
python3 verification/unit-inventory/reproduce_t2963_geolookup.py \
  --native /tmp/t2963-native --rust target/debug/modsec-unit-replay \
  --output /tmp/t2963-row.json
```

The command verifies the pinned local fixture digest and ordinal before dispatch.
The native runner build command, exact observations, and tested SHA are recorded
in [`evidence/T2963/geoLookup-ordinal-1.json`](evidence/T2963/geoLookup-ordinal-1.json).


Reproduce fixed-SHA component observations and reconciliation with:

```sh
bash verification/unit-inventory/reproduce_reconciliation.sh /tmp/unit-accounting
```

The runner is offline and retains unsupported, held, conversion-indeterminate,
and failed assertion outcomes. `evidence/T2844/summary.json` and the detailed
records in [`evidence/T2844/residuals.json`](evidence/T2844/residuals.json) provide counts and raw evidence.
Actual original-runner receipts for the remaining 4323 positions are not
available in this evidence set. The 12 excluded cases, three remaining
`validateByteRange` post-initialization adapter limitations, and one conversion
defect are not represented as successful execution. The focused GeoLookup
result is not a full upstream runner rerun and does not establish registration.
No engine production change or dependency change is part of this work.
