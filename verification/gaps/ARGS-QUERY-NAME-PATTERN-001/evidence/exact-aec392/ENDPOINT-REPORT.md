# Exact current-head paired measurement — participating author evidence

This is participating Designer author evidence, NOT independent verification. Concrete request: measure production checkpoint aec392ac6d29ef78ee00c3ef1b67f765875496de, not earlier 77139b94. A fresh bounded measurement of the explicitly requested exact endpoint was performed; no ancestry-only equivalence claim is used.

BEFORE: actual T-2122 workspace.base `2fc5c691b0d437336dee5658642154927083d941`.
AFTER: explicitly requested production checkpoint `aec392ac6d29ef78ee00c3ef1b67f765875496de`.

## Preservation and provenance

Earlier /tmp physical files did not survive turn teardown. Restored source-only artifact `b20313b1-feb2-49db-91d7-0971609f5efa` (SHA256 b37297e6b78b675a81403c2953c87f9d73e54fff4d32b56c5a340296db93c8af) into /tmp/t2122-evidence; no fixture generator executed and no fixture/client modified. This preserves archived bytes, not historical inode continuity. New BEFORE and AFTER used the SAME restored physical fixtures and inputs. endpoint-before/physical-files.json equals endpoint-after/physical-files.json; endpoint-input-start.json hashes and physical identities remained unchanged. Existing PAIRED-REPORT.md (b2d7) and HEAD-REPORT.md (4da1989) plus their historical raw records remain unchanged; ENDPOINT-REPORT.md alone describes this new exact endpoint. Full public source/reconstruction disclosures remain in REPORT.md; #1033 controls are explicitly reconstructed, not original isolated archive bytes.

Source-built BOTH Rust public API clients in clean disposable checkouts; rebuilt native C++ client against installed unmodified public v3.0.17 using pkg-config. No instrumentation, intervention, product edits, traffic, security research or policy/corpus execution. Only the 28 finite ordinary synthetic fruit pass/log configurations already preserved. Native tx.m_rulesMessages and processURI(uri,method,version); Rust tx.messages(). endpoint-build-identity.txt records endpoints, zero tracked product diffs and executable hashes; endpoint-paired-versions.txt records allowlisted versions, lock hashes and original source tar checksum. No full environment collected.

## Findings

All three source-client builds passed separately (endpoint-before-build.log, endpoint-after-build.log, endpoint-native-build.log). 112 engine invocations exited zero, all rules loaded. Each configuration runs three fresh transactions per engine per endpoint.

Ordered projected compatibility: BEFORE 17/28 (Rust108/native168 records), AFTER24/28 (Rust153/native168). Every new AFTER ordered OBS stream is identical to previously measured b2d7 and 4da1989 streams; this is an actual fresh measurement, not an inferred claim. Both disposable checkout endpoints were verified against their exact required SHA; no claim about moving PR publication is made.

Public pattern chain: BEFORE0/6, AFTER6/6. Literal6/6 and misses0/0 stable. Simple pattern BEFORE0/9, AFTER9/9. Chain downstream immediate/body readbacks remain NECTARINE; simple readbacks MANGO. Renamed/suffix/exact-regex, reverse, equal repeated and missing controls stable. Named #1023 and reconstructed negative #1033 repeated controls stable.

Four configurations still differ: pattern_candidates, pattern_candidates_reverse, pattern_repeat_mixed each Rust6/native9; count_pattern Rust0/native6. Candidate variants retain different later TX/logdata and missing chain event as detailed in PAIRED-REPORT.md. These remain observable limitations, not fixed behavior. No full pattern-query compatibility claim.

endpoint-verification.txt separates successful replay/status/physical-identity/native-stability assertions from incomplete compatibility (24/28). Raw stdout/stderr, ordered OBS projections and comparison.json are under endpoint-before/ and endpoint-after/. OBS normalization keeps order, transaction index, stage, rule ID, message and logdata; raw retains full public message formatting/returns. It omits nonsemantic timestamps/IDs rather than comparing raw debug strings; this is bounded message-projection evidence, not exhaustive §5.3 proof. No product regression tests, Clippy, rustfmt or production -Dwarnings build performed here or implied by client compilation.

## Reproduction

Restore the source archive under /tmp so /tmp/t2122-evidence exists. Use a repository containing the two endpoint commits at /workspace; /tmp/t2122-before and /tmp/t2122-after must be vacant. Run:

    sh /tmp/t2122-evidence/endpoint-reproduction.sh
    python3 /tmp/t2122-evidence/endpoint-verify.py

The script compiles clients from source and uses shared physical fixtures without regeneration. endpoint-verify.py uses preserved historical records to assert exact BEFORE replay and native stability as well as physical identity. endpoint-input-start.json records this measured run's physical identities; the reproduction script refreshes that snapshot before new execution on another filesystem (never compare historical inodes across filesystems). Build/execute paths and commands are retained in the script and comparison argv records. All endpoint assertions and comparisons refer to exact printed SHA values, not moving main or PR base metadata.

Prior manifest files refer to historical measurements and are not current endpoint integrity receipts. CURRENT-MANIFEST.sha256 covers all files in this new archive other than itself. Both endpoint Rust and native clients were freshly source-built; no archived executable was used. Build steps succeeded independently; no regression-test, Clippy or formatting results are claimed.


## Integrity-manifest correction

The prior `CURRENT-MANIFEST.sha256` incorrectly referenced a larger staging/archive tree, including paths absent from this committed evidence directory. It did not verify this checkout. It has been replaced with a manifest of files actually present beneath this directory at this commit; verify from this directory using `sha256sum -c CURRENT-MANIFEST.sha256`. This establishes integrity only for listed committed files and does not claim the absent staging files are retained.
