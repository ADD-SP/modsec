# T-2135 exact checkpoint paired AFTER

Participating Engineering Designer / AUTHOR evidence, NOT independent verification.
Newly measured exact Rust AFTER 2fd83b883ecd6a90b9d0fe66d3c3461f61f41b3c.
Actual fork BEFORE 713dbad0855feb7da2ac977645851fe366d9b4f7 (get_task verified).
Historical measured BEFORE retained unchanged from source artifact
1d04043f-f15e-41f4-ac2d-9d42a5930178; NOT remeasured this turn.
Newly compiled Rust public client and C++ installed unmodified v3.0.17 client.
Same physical files for BOTH clients: evidence/fixtures/*.conf and evidence/inputs.txt.
Restored exact archived bytes because the platform discarded prior /tmp and /root
files between turns. No cross-turn physical inode continuity is claimed.
Public #1029 #7793501680 retained verbatim. Original source inputs were unavailable;
fixtures are the previously disclosed reconstruction, not claimed original rules.

## Findings and assertions

11 configurations x18 transactions =198 observations each side.
Starter 38/90 BEFORE ->90/90 AFTER ordered-message agreement.
Total 81/198 BEFORE ->133/198 AFTER, zero previously agreeing rows regressed.
Distinct interior remains OPEN:65/108 rows differ, NOT a pass.
All 198 adapter stage-success and URI/method/response known-answer assertions pass.
New native raw TSV agrees byte-for-byte with all11 prior native TSVs.
No claim of full compatibility, independent testing, or integration test pass.

For Guava missing/open/closed late gate: native and AFTER each log parent213501
at n1 child0 captureGuava, then n2 child0 captureguava. Late/body/logging expose
n2 child1 pathseed>Guava>guava and pairsstart[seed/Guava][seed>Guava/guava].
BEFORE missing/closed omit parent logs and expose n1 child1; open logs a single
parent after child. Repeated, identity, missing, failed child and no_multi controls
are retained. Interior witnesses remain separate: native propagates outer starter
ID213503 with blank text, not interior ID213501. Their observable discrepancies
are retained in comparison.json and all raw records.

## Commands and checks (separate outcomes)

Executed: bash measure-after.sh /workspace /tmp/t2135-exact-after
Build Rust PASS: locked dev example with RUSTFLAGS='-D warnings'; freshly compiled
in disposable clone detached at the exact requested SHA. current-rust-build.log.
Build C++ PASS: g++ -std=c++17 -Wall -Wextra with pkg-config modsecurity.
Measurement + comparison assertions PASS; current-summary.txt/current-assertions.txt.
Cargo integration/unit tests, Clippy, formatting: NOT RUN, not requested here.
Production source/Cargo manifests/lock match prior measured939ede051c8100245300c16d747a68053b3caac6;
production-tree-equivalence.txt records scoped empty diff and endpoint. Nevertheless
this AFTER was actually rebuilt and measured, not merely reused by equivalence.
Primary /workspace unchanged. No commits, product changes, interventions,
instrumentation, traffic, security tests or safety work.

Reproduce both endpoints: bash reproduce.sh /path/to/repo-with-both-SHAs /tmp/fresh2135
Only AFTER + native: bash measure-after.sh /path/to/repo /tmp/after2135
Scripts compile source clients, not archived binaries. Outputs overwrite local
comparison/raw records. Normalization: semantic ordered rule ID/phase/message/logdata;
strings hex-decoded losslessly; native stage1 vs Rust Continue compared as success.
Both complete raw public stage returns and ordered public messages are retained.
Version/build allowlist only; no environment dumps or credentials. Historical-* files
are explicitly prior939ede measurements and provenance, not current commands.
