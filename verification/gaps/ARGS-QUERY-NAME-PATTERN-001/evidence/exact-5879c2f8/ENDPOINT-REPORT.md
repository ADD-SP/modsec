# Exact current-head paired measurement — participating author evidence

This is participating Designer author evidence, NOT independent verification. Concrete request: measure production checkpoint b9867b6a89ce42ad11a0c6f0b53f6717daa8719d, not an earlier checkpoint. A fresh bounded measurement of the explicitly requested exact endpoint was performed; no ancestry-only equivalence claim is used.

BEFORE: actual T-2122 workspace.base `2fc5c691b0d437336dee5658642154927083d941`.
AFTER: explicitly requested production checkpoint `b9867b6a89ce42ad11a0c6f0b53f6717daa8719d`.

## Preservation and provenance

Earlier /tmp physical files did not survive turn teardown. Restored source-only artifact `7819a4c0-0953-4548-b66e-dbddcfc4cd42` (SHA256 7bf835f76c54577774b4024d62fcfa26bb004083c781c0c3edeec7f50b861521) into /tmp/t2122-evidence; no fixture generator executed and no fixture/client modified. This preserves archived bytes, not historical inode continuity. New BEFORE and AFTER used the SAME restored physical fixtures and inputs. endpoint-before/physical-files.json equals endpoint-after/physical-files.json; endpoint-input-start.json hashes and physical identities remained unchanged. Existing PAIRED-REPORT.md (b2d7) and HEAD-REPORT.md (4da1989) plus their historical raw records remain unchanged; ENDPOINT-REPORT.md alone describes this new exact endpoint. Full public source/reconstruction disclosures remain in REPORT.md; #1033 controls are explicitly reconstructed, not original isolated archive bytes.

Source-built BOTH Rust public API clients in clean disposable checkouts; rebuilt native C++ client against installed unmodified public v3.0.17 using pkg-config. No instrumentation, intervention, product edits, traffic, security research or policy/corpus execution. Only the 28 finite ordinary synthetic fruit pass/log configurations already preserved. Native tx.m_rulesMessages and processURI(uri,method,version); Rust tx.messages(). endpoint-build-identity.txt records endpoints, zero tracked product diffs and executable hashes; endpoint-paired-versions.txt records allowlisted versions, lock hashes and original source tar checksum. No full environment collected.

## Findings

All three source-client builds passed separately (endpoint-before-build.log, endpoint-after-build.log, endpoint-native-build.log). 112 engine invocations exited zero, all rules loaded. Each configuration runs three fresh transactions per engine per endpoint.

Ordered projected compatibility: BEFORE 17/28 (Rust108/native168 records), AFTER24/28 (Rust153/native168). Every new AFTER ordered OBS stream is identical to previously measured b2d7 and 4da1989 streams; this is an actual fresh measurement, not an inferred claim. Both disposable checkout endpoints were verified against their exact required SHA; read_pr confirmed this exact published PR #1040 head before execution.

Public pattern chain: BEFORE0/6, AFTER6/6. Literal6/6 and misses0/0 stable. Simple pattern BEFORE0/9, AFTER9/9. Chain downstream immediate/body readbacks remain NECTARINE; simple readbacks MANGO. Renamed/suffix/exact-regex, reverse, equal repeated and missing controls stable. Named #1023 and reconstructed negative #1033 repeated controls stable.

Four configurations still differ: pattern_candidates, pattern_candidates_reverse, pattern_repeat_mixed each Rust6/native9; count_pattern Rust0/native6. Candidate variants retain different later TX/logdata and missing chain event as detailed in PAIRED-REPORT.md. These remain observable limitations, not fixed behavior. No full pattern-query compatibility claim.

endpoint-verification.txt separates successful replay/status/physical-identity/native-stability assertions from incomplete compatibility (24/28). Raw stdout/stderr, ordered OBS projections and comparison.json are under endpoint-before/ and endpoint-after/. OBS normalization keeps order, transaction index, stage, rule ID, message and logdata; raw retains full public message formatting/returns. It omits nonsemantic timestamps/IDs rather than comparing raw debug strings; this is bounded message-projection evidence, not exhaustive §5.3 proof. No product regression tests, Clippy, rustfmt or production -Dwarnings build performed here or implied by client compilation.

## Reproduction

Restore the source archive under /tmp so /tmp/t2122-evidence exists. Use a repository containing the two endpoint commits at /workspace; /tmp/t2122-before and /tmp/t2122-after must be vacant. Run:

    sh /tmp/t2122-evidence/endpoint-reproduction.sh
    sh /tmp/t2122-evidence/endpoint-metadata.sh
    python3 /tmp/t2122-evidence/endpoint-verify.py

The script compiles clients from source and uses shared physical fixtures without regeneration. endpoint-verify.py uses preserved historical records to assert exact BEFORE replay and native stability as well as physical identity. endpoint-input-start.json records this measured run's physical identities; the reproduction script refreshes that snapshot before new execution on another filesystem (never compare historical inodes across filesystems). Build/execute paths and commands are retained in the script and comparison argv records. All endpoint assertions and comparisons refer to exact printed SHA values, not moving main or PR base metadata.

Prior manifest files refer to historical measurements and are not current endpoint integrity receipts. CURRENT-MANIFEST.sha256 covers all files in this new archive other than itself. Both endpoint Rust and native clients were freshly source-built; no archived executable was used. Build steps succeeded independently; no regression-test, Clippy or formatting results are claimed.

## This handoff

The earlier aec392 measurement is not relabeled: PREVIOUS-ENDPOINT-REPORT-aec392.md identifies that historical report; endpoint-* raw outputs are replaced only by this fresh b9867b6 run. Original historical raw directories elsewhere remain separately scoped. No fixture or client bytes regenerated. The archive includes preserved earlier reports for provenance; CURRENT-MANIFEST is the current file inventory. There are no product changes in the primary checkout. Engineer should screen and retain this exact endpoint evidence, not claim independent verification.

Verifier correction: an added assumption that native stderr must be empty failed because ordinary pass/log rules print `Server log callback is not set` warning records. This is expected public logging, retained verbatim, not an engine error or failed execution. The assumption was replaced with a bounded check that all such lines are ordinary native rule logs. Earlier build/execution/identity successes remain valid; corrected verifier rerun passed.
