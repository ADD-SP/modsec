# T-2135 requested production AFTER paired observations

Participating Engineering Designer / author evidence, NOT independent review.
Requested exact production AFTER: 939ede051c8100245300c16d747a68053b3caac6.
Actual task workspace.base BEFORE: 713dbad0855feb7da2ac977645851fe366d9b4f7
(verified get_task in this turn). BEFORE raw records reused from artifact
a54889b3-c1d9-4e28-9b27-83eca33033eb, sha256
94833093342997b60df76ba055f232f6b319edfe8d8f8e08212f216c35bb145b;
these are actual historical measurements, not rerun or newly inferred values.
Public source comment #1029 #7793501680 is retained verbatim in evidence.

## Actual commands and scope

Clean local disposable source clone of /workspace; detached checkout of exact
AFTER SHA; verified clean status before adding only the public API example client.
No production or test sources changed. Rust client freshly compiled:
CARGO_TARGET_DIR=/tmp/t2135-target-production RUSTFLAGS='-D warnings' cargo build
--locked --manifest-path /tmp/t2135-production-after/source/Cargo.toml -p modsec
--example probe2135
PASS (build.log). Native client freshly compiled with g++ -std=c++17 -Wall -Wextra
and $(pkg-config --cflags --libs modsecurity); PASS (native-build.log).
Both clients invoked each of the 11 .conf paths in
/tmp/t2135-minimal-source/evidence/fixtures with the SAME physical
/tmp/t2135-minimal-source/evidence/inputs.txt (18 lines). physical-files.txt
records current inodes; physical-input-hashes.txt records exact bytes.
Rust public Engine/Request/tx.messages()/message_contexts(); native installed
unmodified public 3.0.17 processURI(uri,"GET","1.1") and tx.m_rulesMessages.
Native runtime whoAmI and compile versions recorded in after-versions.txt.
All transactions local, fixed benign fruit pass/log; no traffic, intervention API,
instrumentation, safety work or production changes.

## Findings

11 configurations x18 ordered transactions =198 comparisons per endpoint.
BEFORE 81/198 exact ordered message agreement; production AFTER 133/198.
Starter configurations chain, identity, child_miss, no_multi, repeat: AFTER 90/90
agreement vs BEFORE 38/90. No previously agreeing row regresses.
Fresh native raw TSV is byte-identical to all 11 retained native files.
All stage-return and URI/method/response known-answer adapter assertions pass.
These are observable comparison assertions, NOT the integration test suite.
Build PASS; tests/Clippy/fmt NOT RUN in this measurement turn. Requester's known
failing starter integration assertion is not contradicted by a claimed test pass:
we measured public behavior only and leave typed assertion diagnosis to author.

For Guava missing/open/closed gate, native and AFTER both emit two parent ID213501
messages BEFORE child counter changes: n1/child0/captureGuava, n2/child0/captureguava.
Late, phase2 and phase5 witnesses retain n2/child1, captureguava,
path seed>Guava>guava and pairs start[seed/Guava][seed>Guava/guava].
BEFORE has late n1/child1 and only seed>guava; no parent message for missing/closed,
one parent message after child for open. Full ordered records in raw TSV and
comparison.json; decoded absent/open/closed transcripts in comparison-summary.txt.
Identity, duplicate labels, misses and controls all included without sorting,
deduplicating or rewriting captures. Stage native success1/Rust Continue mapped
only for adapter-success assertions; raw values retained. Message tuple comparison
is exact ID, phase, text and logdata, in order, hex decoded only.

Interior scope explicitly OPEN: 65/108 differences remain (same as historical
measurements). interior_no_multi18/18 agrees, each of the other five interior
configurations5/18 agrees. Do not claim interior propagation fixed, or interpret
native blank starter message text as an interior ID message.

## Reproduction and limitations

Source-only bundle contains clients, fixtures, exact inputs, raw/decoded records,
comparison script, allowlisted versions/settings/paths and this report; no binaries,
full environments, caches, credentials or source instrumentation.
Run: bash reproduce.sh /path/to/repo-containing-both-endpoints /tmp/fresh-pair2135
It compiles both clients and both Rust endpoints with distinct target directories,
using the same physical fixture paths. Wrapper syntax checked; its constituent
AFTER/native commands were actually run this turn; BEFORE commands were run in the
historical measurement. Analyze with python3 analyze.py (actually rerun here).

Previous /tmp files did NOT survive workspace restoration. Exact source bytes
were restored from the verified archive above. No cross-turn inode continuity
is claimed. This turn native and AFTER share exact physical restored files;
BEFORE uses identical archived bytes, not surviving original inodes. Fixture
restoration is not a reconstruction or modification. Preserve this directory
for subsequent measurements where possible; archive is lossless fallback.
No original #1029 execution files were available in earlier work; initial fixture
reconstruction from the public comment and added finite scoped variants remains
a limitation. No claim beyond these inputs, endpoints and public observables.
