# Exact current production checkpoint: author measurement

Participating Engineering Designer evidence, **not independent verification**.

Concrete requested AFTER: `2b79416bf3c5491690c2a0bf39d76be7609df5fc` (T-2122 checkpoint). Actual task fork BEFORE: `2fc5c691b0d437336dee5658642154927083d941`. AFTER was freshly source-built and executed in disposable `/tmp/t2122-current`, its Git endpoint asserted exactly. BEFORE results are the preserved measured `endpoint-before/` records, NOT newly rerun or inferred. The installed unmodified public v3.0.17 was freshly exercised again using a rebuilt C++ client. On this turn read_pr #1040 returned the exact same published head `2b79416bf3c5491690c2a0bf39d76be7609df5fc`; task checkpoint and actual disposable Git endpoint agree.

## Preservation and method

Restored prior archive `afc7c421-9bbc-45ea-affd-32830419c88d`, SHA256 `1d676ea16fa6bfffc4fff1511039b1428e6277c0af161620e9bbaf5ae34964a7`. Physical scratch files did not survive turn reset; restoration preserves exact bytes, not historical inodes. No fixture/client generation or editing. Both current clients read the same restored physical rule files and identical inputs.json values. Hashes match preserved BEFORE; current physical identities/hashes stayed unchanged during execution. current-input-start.json and current-after/physical-files.json retain receipts. Historical reports/records remain separately labeled, not relabeled to the new endpoint. Original public provenance and explicit #1033 reconstruction limitations are in REPORT.md and preserved full public bodies.

Only 28 fixed synthetic ordinary fruit pass/log configurations, three fresh transactions per configuration/engine, no external traffic, interventions, instrumentation, safety/security testing, policies or corpus. Rust public tx.messages(); native public tx.m_rulesMessages, processURI(uri,method,version), pkg-config modsecurity. No product edits or implementation commits. Native installed library was not rebuilt or independently authenticated beyond recorded public runtime/pkg-config versions and supplied source-archive checksum.

## Actual observations and assertion outcomes

56 AFTER engine invocations exited zero; all loads accepted. Raw stdout/stderr, ordered OBS streams and comparison.json retained in current-after/. Compatibility is **24/28**, Rust153/native168 message records, versus preserved BEFORE17/28, Rust108/native168. These are message-projection comparisons, not exhaustive API equivalence. All current ordered OBS streams equal prior measured b9867b6 streams; this is measured, not inferred from source ancestry. Native OBS streams equal preserved BEFORE, with fixture hashes unchanged.

* Public #1026 pattern chain: BEFORE0/native6; AFTER6/native6. Literal6/6, pattern/literal miss0/0. Immediate headers and later body witnesses show `|||TX:query_seen|NECTARINE`.
* Simple-rule pattern: BEFORE0/native9; AFTER9/native9. Later readbacks are `|||TX:query_seen|MANGO`, distinguishing simple from chained behavior.
* Renamed, suffix, exact anchored regex, reverse order, equal repeated-name and missing controls agree. Exact named #1023 and reconstructed negative #1033 repeated controls agree, unchanged.
* Four residual differences: pattern_candidates, pattern_candidates_reverse, pattern_repeat_mixed each Rust6/native9; count_pattern Rust0/native6. Candidate forward Rust witnesses `1|0|seed-MANGO||PLUM`, native `2|1|seed-MANGO-PLUM|PLUM|PLUM` plus native chain event. Reverse Rust `1|0|seed-PLUM||MANGO`, native `2|1|seed-PLUM-MANGO|MANGO|MANGO` plus chain event. Mixed repeats retain the forward mismatch. Pattern count remains absent in Rust versus native chain/readbacks. The exact current checkpoint retains these observed limitations.

current-verify.py assertions passed for endpoint data lengths, loads, zero process exits, native runtime version, native stability, restored hashes/current physical identity, and equality with previous measured ordered projections. This does NOT assert 28/28 compatibility. Native ordinary warning logs remain in stderr; they are expected pass/log records, not execution failures. No failed check hidden.

Normalization extracts OBS lines without sorting or rewriting: transaction index, phase, rule ID, message, expanded logdata and event order retained; raw retains public message/debug formatting and stage returns. Timestamps, nondeterministic transaction identifiers and engine-specific prose are outside the comparison projection. Full metadata, audit/error sink behavior, response/persistence and arbitrary selector/operator/transform behavior are not verified. No full compatibility claim.

## Separate check ledger

- Rust client build: `cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-current/Cargo.toml` — passed in 21.53s, current-rust-build.log, exact requested SHA, default dev configuration.
- C++ client build: `c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native-current` — passed, current-native-build.log.
- Paired execution — completed, 56 zero exits, 24 equal/4 unequal configurations; current-summary.txt and raw records.
- Evidence assertions — passed, current-verification.txt. Product regressions, Clippy, formatting, production -Dwarnings build — not run or implied here.

Allowlisted identity/version data in current-identity-versions.txt: exact Git endpoint, tracked diff (empty), scratch-only untracked client/build path, lock/executable hashes, Rust/Cargo/compiler versions, modsecurity version and supplied source tar checksum. No full environment or cache/credential settings captured.

## Reproduction

Restore source archive beneath /tmp, making `/tmp/t2122-evidence`; repository at /workspace must contain the exact requested commit. Ensure `/tmp/t2122-current` is vacant. Run:

    sh /tmp/t2122-evidence/current-reproduction.sh
    python3 /tmp/t2122-evidence/current-verify.py

This rebuilds both clients and reuses preserved physical fixtures, refreshing current physical-identity receipts. Do not rerun prepare.py/extend.py (provenance only). Preserved BEFORE can be rerun separately with endpoint-reproduction.sh when explicitly needed; it is not repeated by this AFTER script. CURRENT-MANIFEST.sha256 covers this archive's current source-only files except itself; historical manifests/reports retain their historical scopes.
