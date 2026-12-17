# T-2395 author measurement at 81c5a1f3d9b2b64beba01848a30b0a707154d3f0

Participating Designer author evidence, NOT independent review or acceptance.
This report supersedes earlier interpretation for this endpoint. No product edits.

## Measured endpoints and scope
BEFORE actual task workspace.base: 6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21.
AFTER requested checkpoint: 81c5a1f3d9b2b64beba01848a30b0a707154d3f0.
Clean disposable source checkouts, installed unmodified v3.0.17 through C++
public API (pkg-config and runtime receipts retained). Ordinary synthetic fruit
text/plain, pass/log only. 11 shared configurations, 12 ordered transactions;
see REPORT.md for lifecycle, scope and client method. No intervention calls,
network, instrumentation, security testing or implicit Rust audit I/O.

## Observed results and assertions
All 11 configurations accepted. 60 phase/logging receipts per engine/endpoint
show native 1 / Rust Ok(Continue). Ordered rule messages agree 12/12.
BEFORE has 11 explicit unsupported C/E receipts, one exact normalized AZ control;
no inference of BEFORE body bytes. before/assertions.txt passes that limited check.
AFTER emits all 12 records; only four are exact-byte equal: both-1, empty-0,
absent-0, neither-0. after/assertions.txt FAILS the explicit full-byte assertion.

Seven failures differ ONLY by one missing LF immediately before Z: both-0,
request-0, response-0, off-0, reqoff-0, rspoff-0, canonical-0. For both-0 native
ends `mango plum\n\n\n---fruitbnd---Z--\n\n`, Rust ends
`mango plum\n\n---fruitbnd---Z--\n\n`. Earlier extra LF before C/E is gone.
The eighth failure partial-0 additionally differs in body bytes: native C `apple`
and E `mango` (5-byte ProcessPartial), Rust C `apple pear`, E `mango plum`.
This corrects any prior broad statement that processed prefixes matched.
Do not claim successful byte compatibility. See after/framing-observations.txt
for EVERY escaped full record and comparison.json for ordered messages/results.
No root cause or independent verification claim.

## Preservation, normalization and reproduction
Physical scratch did not survive turn reset. Restored original source-only
artifact d19ab63d-af6a-4e55-883d-d19bba218c43 at
/tmp/t2395-author-pair.Jq0wJH; original inputs-sha256.txt ALL verified. New
native, BEFORE and AFTER runs all read SAME restored physical files, unchanged
between executions. Hashes and inodes rechecked afterwards. Cross-turn original
inode continuity cannot be claimed. Preserve current physical tree if available;
archive preserves bytes, not identities. Historical observations are labeled.
Normalize ONLY native random Serial boundary and wall time; keep synthetic stable
transaction labels/addresses, semantic association and transaction order intact.
Raw native logs and Rust bytes plus normalized full records are retained.

Restore archive at that exact private path (mode 700). Move before/after output
directories aside; recreate fresh ones, with no root native-*.log (Serial appends).
Clone /workspace into before-source and after-source; checkout --detach the exact
SHAs above, verify rev-parse and clean tracked status. Run `bash run-pair.sh`, then
`python3 assert_after.py "$PWD"` (currently expected FAIL). The client is compiled
from retained public source. Source Cargo.lock is copied into scratch clients;
first offline build adds scratch package, second --offline --locked build succeeds.
No product dependency modifications. Scoped source/client registry lock comparison
must be reported separately from the failing byte assertion. Build is stable debug;
inherited settings unchanged. No product tests, Clippy, formatting, coverage or
safety evidence claimed; build success is separate from assertion failure.
Environment only allowlisted compiler/package versions, reference tar hash and
build/source paths. Clients and reproduction scripts are benign local helpers;
body files contain only the stated fruit text.

## Proposed versioned §5.5 report for Engineer
Keep selected-body framing gap OPEN at this SHA: original extra C/E separators
fixed, remaining missing LF before final Z; add processed-prefix discrepancy
observation with its own root-cause assessment (do not merge causes speculatively).
Retain all raw inputs, observations and failing assertions. Later author rerun is
not independent confirmation and cannot itself close a gap.
