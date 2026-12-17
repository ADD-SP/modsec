# T-2108 paired author measurements, 2026-12-17

Participating designer evidence, **not independent verification or review**.
BEFORE is actual task workspace.base `cef124f45ffdefb0ed7cd6ecd2f856df14d08414`.
AFTER is exact unpatched production checkpoint `bd24085431bfaef45df43c6c8c6b51a2204a804f`.
Job `job-0000000000004005` rebuilt AFTER from source with locked dependencies and an empty target directory; exit 0. This supersedes scratch-prototype results only for the production AFTER observations. Product source was untouched except adding the standalone public client in a disposable checkout.

## Observed comparison (not an assertion of compatibility)

| 77 preserved cases | Native v3.0.17 | Rust BEFORE | Rust AFTER |
|---|---:|---:|---:|
| Accepted |61|35|47|
| Rejected |16|42|30|
| Load + ordered messages/tags agreement with native |77|51|63|

Both Rust load(text) and load_file outcomes agree in every measured case. Every Rust-accepted case matches native ordered rule identities, messages, logdata and literal tag bytes, including duplicates; all accepted load_file origins match native paths/lines. Sixteen cases reject on both throughout. No accepted control regressed, no newly swallowed following rule was observed. Fourteen open-next/middle controls reject both; accepted closed-next/middle controls retain following rules and order (closed-CR controls remain mismatched rejections).

Twelve cases change from Rust reject to Rust accept and match native exactly: all six original open-EOF counterexamples (CRCR, triple LF, triple CRLF, LF+CRLF, CRLF+LF, CRLF+CR), plus new LF4, CR7, CRLF5 and mixed5/mixed9/mixed17 open EOF runs. No previously accepted observation changed.

Remaining 14 mismatches are all native accept / Rust reject: six original text/quote cases; five closed-CR cases (three original plus CR7 EOF/middle); three new mixed5 followed by significant space/tab/fruit. Full case IDs and observations are in after/comparison.json; no differing labels among accepted cases. No claim of full compatibility or gap closure.

Supplemental public comment 7792838281 matrix: 55 physical files, AFTER only in this report; native accepts49, Rust37, ordered agreement43/55. All Rust-accepted cases and file origins match. Remaining12 text/comment/no-outer cases are listed individually in after/public-comparison.json. This overlaps the 77 set; do not add counts as distinct cases. No production BEFORE measurement for these extra55 is claimed.

Public return conventions are retained raw, not asserted numerically equal. In 77 cases native has 1464 stage returns=1 and 244 processURI returns=1 in both runs. Each Rust loader has 840 BEFORE /1128 AFTER stage returns=Ok(Continue). OPTIONS, GET, OPTIONS, POST transactions use URI /pear and version1.1; no network or intervention APIs.

## Source, reproduction and normalization

Use source clients probe.cpp/probe.rs and run.sh. The native client uses public tx.m_rulesMessages and processURI(uri,method,version), linked via pkg-config modsecurity to installed unmodified v3.0.17. Rust uses public tx.messages(). No instrumentation or library rebuild; both clients rebuilt from source. Rust source compiled at each exact checkout with Cargo.lock and RUSTFLAGS=-D warnings. All builds/runs succeeded; no tests, Clippy, formatting or coverage are claimed by this measurement. Earlier source-client private-field compile failure is retained in BEFORE, followed by successful public-getter build.

Extract this archive into /tmp; the two roots must be /tmp/t2108-evidence and /tmp/t2108-design-evidence. All engines read the same physical files, not per-engine copies. Fixtures are not regenerated between runs. Hashes are checked around77 measurements. Across disposable-job/turn boundaries /tmp was reset: exact file bytes were restored from artifacts, not the same inode. This limitation prevents claiming uninterrupted physical preservation across turns; within each paired engine run the exact same shared physical paths/files were used.

For each SHA, in a clean disposable source checkout PRODUCT:

    cp /tmp/t2108-evidence/probe.rs "$PRODUCT/crates/modsec/examples/t2108_measure.rs"
    bash /tmp/t2108-evidence/run.sh "$PRODUCT" /tmp/t2108-evidence/REMEASURE
    python3 /tmp/t2108-evidence/compare.py REMEASURE

Use distinct output directories per revision, and verify git rev-parse HEAD equals the intended full SHA first. Existing before/after contain measured raw records, normalized projections, Cargo.lock, source/build logs and product-sha.txt. To repeat public55 after the build:

    D=/tmp/t2108-evidence/REMEASURE
    "$D/native" /tmp/t2108-design-evidence/manifest > "$D/public-native.raw"
    "$D/clean-target/debug/examples/t2108_measure" /tmp/t2108-design-evidence/manifest > "$D/public-rust.raw"
    "$D/clean-target/debug/examples/t2108_measure" /tmp/t2108-design-evidence/manifest file > "$D/public-rust-file.raw"

compare.py preserves LOAD/TX/COUNT/MSG/TAG/ORIGIN ordering, case key from FILE path, exact strings in hex. Origins are compared for load_file, excluded for text load (no source path by that API). Error prose and API-specific successful return representations remain in raw, excluded from normalized semantic projection. summarize2108.py produces supplemental public55 normalized records and changed-admission summary; its paths refer to retained before/after.

## Environment and limits

rustc1.100.1 (20ddd0171), cargo1.100.1 (3acc79c0c), g++14.2.0; installed pkg-config modsecurity3.0.17; Linux x86_64. Native flags: -std=c++17, pkg-config --cflags --libs modsecurity, -Wl,-rpath,/usr/local/lib. Reference archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. See allowlisted versions.txt for exact strings. No full environment/cache/credential settings collected. Inputs are fixed local benign pass/log labels, no security tests, scenarios, suite execution, traffic or interventions. Evidence contains sources, inputs, logs and observed records only; no binary, target cache, product patch or production changes. Scope is finite fixed cases, not a general correctness proof.
