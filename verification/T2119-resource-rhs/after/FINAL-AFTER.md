# T2119 final-checkpoint paired author evidence

Participating Engineering Designer evidence; NOT independent review/verification. This report supersedes the candidate endpoint in AFTER.md only; that earlier report is retained for provenance.

## Measured endpoints
BEFORE is actual task fork `2fc5c691b0d437336dee5658642154927083d941` (retained original measured results). Final AFTER was actually rebuilt and measured at requested exact production checkpoint `8dc6424c6481228d3602c8c0b61af107b84a8248`. Fresh disposable local clone command: `git clone --quiet --no-hardlinks --no-checkout /workspace /tmp/t2119-after`, then `git -C /tmp/t2119-after checkout --quiet --detach 8dc6424c6481228d3602c8c0b61af107b84a8248`. Actual HEAD verified equal; source-status-final.txt is empty. No product edits or instrumentation. Cached dependencies may be reused; no uncached-build claim.

Prior physical /tmp files again did not survive turn reset. The full prior source-only archive `6e60974d-c7b5-49fd-b53b-ffbb76fe4663` was restored into `/tmp/t2119-evidence`, verified archive SHA256 `635bfae88d68b12c92ec4291d5670e34ed77bc9f1afc23011b056dcadcdff68a`. All 16 original input hashes checked before and after this run. This preserves exact bytes, NOT continuous inode identity across resets. During this run both source clients read the SAME physical cases/*.conf and inputs.txt. No rule/control rewriting.

## Findings and assertions
All 15 configurations load on both sides. Exactly 13 have identical ordered public message snapshots; those Rust executions finish every requested phase without error. Colon and dot RHS give phase-3 juice=11 and an exact-value consumer matches. Mixed literal/colon/dot expansion gives ripe-11-11-11-end; byte value ripe_guava/é:seed is retained. Bound absent members, same-phase updates, later changes and literal/TX/arithmetic controls agree in this measured scope.

Two measured unresolved differences remain, NOT passes:
- key_case: binding Guava-bin after guava-bin sees prior pulp=23;juice=23 on native already in phase 1; Rust sees empty. Distinct lime-bin remains isolated. This precedes the RHS assignment and is not established as an RHS-only discrepancy.
- unbound: native completes with empty logged values; Rust phase 2 reports InvalidSetVar and subsequent phases PreviousExecutionFailed. Bound-but-absent members agree and are separate.

15/15 known-outcome assertions passed means 13 equality assertions plus TWO expected inequalities, not 15 compatible cases. Final Rust raw output is byte-identical to earlier measured 7f01438 candidate for all 15 files (final-vs-earlier.json). Recompiled unmodified installed native v3.0.17 repeats the original native normalized output for all 15. Full raw ordered observations remain in raw/; comparison.json and after-assertions.json distinguish observed equality from assertion outcome. Earlier candidate raw Rust observations are retained in earlier-after-7f01438/.

## Reproduction and checks
From this evidence directory run `bash reproduce-after.sh /path/to/repository-containing-both-exact-SHAs`, with unused `/tmp/t2119-before` and `/tmp/t2119-after` paths. The script source-compiles both clients and shares the physical input files. Current actual Rust command: `bash run.sh after /tmp/t2119-after 8dc6424c6481228d3602c8c0b61af107b84a8248`.

Build: `RUSTFLAGS='-D warnings' cargo build --locked --offline` passed for scratch client and final exact dependency, dev configuration. Native: `g++ -std=c++17 -O2 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2119-native` passed; each `cases/*.conf` executed with inputs.txt, output in raw/*.native-after.txt. `python3 verify-after.py`, `python3 summarize.py`, and input hash checks passed. Versions, flags, architecture and native release checksum are allowlisted in settings-final.txt; no full environment collected. Product tests, Clippy, formatting, Safety and clean production acceptance were NOT executed or claimed under this evidence-only assignment.

## Limitations
Public #7793168163 full text is retained in public-7793168163.txt, but its exact original source was unavailable. Per Driver direction, this is not an access blocker: findings use retained public report facts and measured reconstructions; NO exact-original replay claim. No substituted USAGE control is represented as original.

Normalization selects exact `record ` rows preserving order, duplicates, transaction/phase IDs and values, with phase-return lines separately retained. Built-in native wording and random identifiers are not equated; raw remains available. This is finite benign fruit pass/log evidence only, not full audit/error-log equivalence, restart/expiry/deletion/malformed input coverage, broad conformance, or independent acceptance. No traffic, intervention calls, security testing, corpus/scenario execution, credentials or instrumentation. Source-only archive excludes executables and target/cache directories.
