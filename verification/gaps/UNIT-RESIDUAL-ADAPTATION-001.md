# UNIT-RESIDUAL-ADAPTATION-001

- Category: verification fault / explicit capability limitation.
- Status: open, partial execution; independent verification pending. No self-closure.
- Discovery revision: `44ccd12406e7d321eedbd58e27714ca4a108b81d`.
- Measured revision: `d3bed59ce991c21a34b3a3c63e3f361a11581074`.
- Task: T-2808. Original manifests: #1341 (operators), #1334 (transformations).
- Original input and expectations: unchanged pinned `verification/unit-inventory/{sources.json,cases.jsonl}`.
- Scope: all 38 original held operator rows; indeterminate original transformation #5.

## Results and permanent originals

22 of the original 38 now have actual agreeing paired booleans and original ret
assertion passes: 12 checksum, six local pmFromFile, four unconfigured geoLookup.
No production change. All 3,955 original operator rows remain recorded, including
native-only observations, errors, unsupported records and internal metadata.
`verification/unit-replay/evidence/T2808/original-residuals.json` traces all 38.
The full raw original inputs/requests/results, exact source snapshot, commands,
versions and archive checks are artifact `cd0b3be5-a691-460f-b9f1-3513ed3180e5`
(SHA-256 `86e59021750f4aeae84ee0749aae422e4a266724fe458edc6e79553d947e8d38`).

Remaining: `geoLookup.json#1` nonempty operand public-load rejection; three
`validateByteRange.json#1,2,3` strict public-constructor rejections with no
post-error handle; 12 security-language rows excluded by inert-only scope.
Exact positions, root causes and limits are in `verification/unit-replay/PAIRED-OPERATORS.md`.
Neither database absence nor reference expectation can justify erasing an operand.

`UNIT-RESIDUAL-ADAPTATION-001/indeterminate-original.json` preserves the exact
`transformations/escapeSeqDecode.json#5` source checksum/case and minimized
conversion input. In pristine `test/unit/unit_test.cc::json2bin`, `%3x` fails
without assigning `p`, which is an uninitialized local. Both input and expected
output contain the problematic conversion. No trustworthy deterministic native
bytes exist to submit to the transformation component. Do not execute that
indeterminate conversion, choose an arbitrary byte, instrument or alter sources.
Permanent regression checks the pinned original and both independent conversion
failures, null results/compatibility, internal ret classification and no dispatch.
Existing shared phpArgsNames expectation deviations and base64Decode NUL gap
remain unchanged and open as previously recorded.

## Reproduce

```sh
bash verification/unit-replay/reproduce_operators.sh /tmp/unit-operators
PYTHONPATH=verification/unit-replay python3 -m unittest test_transformation_execution.TransformationExecutionTests.test_original_indeterminate_conversion_retains_both_failures -v
```

The paired script authenticates the same original sources and local resource,
never sends expectations to either executable, and never configures geo lookup
or resolves addresses. Native no-database early return is source-audited.
This is limited operator/component evidence, not full stage/log compatibility
or §2.2 completion. All root blockers remain subject to independent review.

## Existing entry-point regression found and repaired

Running the full existing Python suite exposed 10 failures and one error:
`cargo run -p modsec-unit-replay` became ambiguous after a second binary was
added on the baseline. Failure artifact `2621eb10-15b1-4f85-837e-d804e154455b`.
Set the package's `default-run` to the historical binary; explicit execution
remains separately selectable. All 61 existing/new Python tests then passed,
with real transformation clients and no skips, artifact
`b7382d29-d09b-4d4b-963f-0984f0dee59a`. This changes command selection, not
fixture semantics or dependencies. Keep all existing test entry points.

## T-2844 fixed-main refresh (not closure)

At `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`, fresh offline original
component replay retains 3955 operators (3939 paired agreements, same 16 held)
and 381 transformations (380 actual agreements, one indeterminate conversion).
Eleven phpArgsNames pairs still fail both original expectations. The original
base64Decode #5 now agrees and passes on both sides; the historical disagreement
is superseded only for this fixed-version original. No production change here.
See `verification/unit-inventory/RECONCILIATION.md` and `evidence/T2844/` there
for exact original residuals, raw transport reauthentication and full-ledger hash.
All 4336 original-harness registration states remain unknown; 4329 has no
occurrence receipt and cannot justify seven omissions. Full official suite
execution and independent confirmation remain open. Scope exclusions, adapter
limitations, internal metadata and reference-harness defects are not passes.

## T-2890 selection/receipt increment (not closure)

See `UNIT-SELECTION-IDENTITY-001.json` and `verification/unit-inventory/SELECTION.md`.
The pristine structural selector now maps all 4336 source identities without
conversion; actual benign original-runner receipts exist for 13 phpArgsNames
positions. Both adapters agree on actual bytes for all 13, with the same 2/11
original assertion pass/fail split. Eleven printed original expected/actual pairs
also agree with native adapter actuals. The numeric :N suffix does not filter
UNIT execution. Historical 4329 identity evidence remains unavailable. Missing
original receipts alone are not a §5.2 adapter blocker or instrumentation premise.
All existing exclusions and indeterminate conversion holds are unchanged.
