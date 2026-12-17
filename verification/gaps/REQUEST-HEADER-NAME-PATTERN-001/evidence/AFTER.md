# Paired author evidence endpoints

Participating Designer agent-5455 performed source-only BEFORE/AFTER comparisons.
These measurements are author evidence, not independent verification, review,
Safety or acceptance. Raw records and reproduction inputs/scripts are preserved
in the corresponding endpoint directories.

## Exact source endpoint `7ae2dc3370978aef3d25a5dcff2f13ff674617d0`

Designer archive artifact `fcb2298e-1222-4396-8fba-9c04fd15b52c`, SHA-256
`f367070faf57412396c292748dee91b769c59d9cbd0029b471774293e22ae78b`, has been
extracted without modification to `paired-after-7ae2dc3370978aef3d25a5dcff2f13ff674617d0/`.
Its report asserts exact clean source endpoint and retains source-built clients,
shared physical rule/input files, raw ordered outputs, normalized results,
commands, versions, and scope limitations. It reuses the recorded BEFORE
measurements (not rerun). Reported comparison: three configs x nine transactions;
27/27 control message equality; 15/27 selected/effect complete-message equality,
with 12 selected/effect differences still recorded. This is not full parity.
See the preserved `REPORT.md`, `pairs/REPORT.md`, `comparison.json`, and raw
records for details. The evidence covers disclosed ordinary request projections,
not response or mixed-selector execution.

## Current production checkpoint `ae98a1de141cf79db9b396b20b403a7d584ff167`

This checkpoint restores the missing permanent `REQUEST_HEADERS_NAMES` order
regression test only; production source is unchanged from the Designer-measured
7ae2dc endpoint. The test was independently executed by the author at the new
checkpoint. Designer has been asked for an exact-checkpoint paired AFTER refresh;
that result is pending and must not be inferred from this prior measurement.

## Earlier measurements

Earlier measurements at endpoints 661ff79e, 14fec52c, and 403d0fd6 are retained
in the prior evidence records and are distinct endpoints/results. They are not
substitutes for the above or for the pending exact-checkpoint refresh. Refer to
the endpoint-specific reports and hashes; do not combine endpoints without
preserving provenance.
