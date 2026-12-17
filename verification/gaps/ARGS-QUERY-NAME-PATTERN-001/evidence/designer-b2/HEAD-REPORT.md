# Exact current-head paired measurement — participating author evidence

This is participating Designer author evidence, NOT independent verification. Concrete request: determine whether current PR #1040 endpoint needs remeasurement after b2d7. Current endpoint contains integrated production changes (evaluate/action/source paths), so a fresh bounded measurement was performed rather than inferring identical behavior from an evidence-only characterization.

BEFORE: actual T-2122 workspace.base `2fc5c691b0d437336dee5658642154927083d941`.
AFTER: published PR head `4da198972ff1c76e8a205d8a8585fb9678dc3826`.

## Preservation and provenance

Earlier /tmp physical files did not survive turn teardown. Restored source-only artifact `625c1723-5298-457f-86dc-c225d290492a` (SHA256 c011f389f3427faa09ee94d7d39b4843c498a2369b0b9836e4d79004df232200) into /tmp/t2122-evidence; no fixture generator executed and no fixture/client modified. This preserves archived bytes, not historical inode continuity. New BEFORE and AFTER used the SAME restored physical fixtures and inputs. head-before/physical-files.json equals head-after/physical-files.json; head-input-start.json hashes and physical identities remained unchanged. Existing PAIRED-REPORT.md and historical records remain unchanged and refer to b2d7, not current head. Full public source/reconstruction disclosures remain in REPORT.md; #1033 controls are explicitly reconstructed, not original isolated archive bytes.

Source-built BOTH Rust public API clients in clean disposable checkouts; rebuilt native C++ client against installed unmodified public v3.0.17 using pkg-config. No instrumentation, intervention, product edits, traffic, security research or policy/corpus execution. Only the 28 finite ordinary synthetic fruit pass/log configurations already preserved. Native tx.m_rulesMessages and processURI(uri,method,version); Rust tx.messages(). head-build-identity.txt records endpoints, zero tracked product diffs and executable hashes; head-paired-versions.txt records allowlisted versions, lock hashes and original source tar checksum. No full environment collected.

## Findings

All three source-client builds passed separately (head-before-build.log, head-after-build.log, head-native-build.log). 112 engine invocations exited zero, all rules loaded. Each configuration runs three fresh transactions per engine per endpoint.

Ordered projected compatibility: BEFORE 17/28 (Rust108/native168 records), AFTER24/28 (Rust153/native168). Every current AFTER ordered OBS stream is identical to previously measured b2d7 streams; this is now an actual measurement, not an inferred claim.

Public pattern chain: BEFORE0/6, AFTER6/6. Literal6/6 and misses0/0 stable. Simple pattern BEFORE0/9, AFTER9/9. Chain downstream immediate/body readbacks remain NECTARINE; simple readbacks MANGO. Renamed/suffix/exact-regex, reverse, equal repeated and missing controls stable. Named #1023 and reconstructed negative #1033 repeated controls stable.

Four configurations still differ: pattern_candidates, pattern_candidates_reverse, pattern_repeat_mixed each Rust6/native9; count_pattern Rust0/native6. Candidate variants retain different later TX/logdata and missing chain event as detailed in PAIRED-REPORT.md. These remain observable limitations, not fixed behavior. No full pattern-query compatibility claim.

head-verification.txt separates successful replay/status/physical-identity/native-stability assertions from incomplete compatibility (24/28). Raw stdout/stderr, ordered OBS projections and comparison.json are under head-before/ and head-after/. OBS normalization keeps order, transaction index, stage, rule ID, message and logdata; raw retains full public message formatting/returns. It omits nonsemantic timestamps/IDs rather than comparing raw debug strings; this is bounded message-projection evidence, not exhaustive §5.3 proof. No product regression tests, Clippy, rustfmt or production -Dwarnings build performed here or implied by client compilation.

## Reproduction

Restore the source archive under /tmp so /tmp/t2122-evidence exists. Use a repository containing the two endpoint commits at /workspace; /tmp/t2122-before and /tmp/t2122-after must be vacant. Run:

    sh /tmp/t2122-evidence/head-reproduction.sh
    python3 /tmp/t2122-evidence/head-verify.py

The script compiles clients from source and uses shared physical fixtures without regeneration. head-verify.py uses preserved historical records to assert exact BEFORE replay and native stability as well as physical identity. head-input-start.json records this measured run's physical identities; the reproduction script refreshes that snapshot before new execution on another filesystem (never compare historical inodes across filesystems). Build/execute paths and commands are retained in the script and comparison argv records. All endpoint assertions and comparisons refer to exact printed SHA values, not moving main or PR base metadata.
