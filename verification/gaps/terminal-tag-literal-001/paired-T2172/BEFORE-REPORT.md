# T-2172 participating BEFORE measurement

Measured by agent-5144, participating Engineering Designer (NOT independent).
Source endpoint: task workspace.base df1f3afd3ce20ed13b8778b11f9c1a025702f2bd, asserted in clean disposable local clone /tmp/t2172-product. Product source untouched; added standalone scratch public-API example only in clone. Primary /workspace untouched.

## Inputs and actual result

Read complete public PR #1048 discussion via read_discussion, all 5 items, next_offset null. Full comment 7795628021 is public-comment.md. Extracted its native.cpp, rust.rs, materialize.py and compare-public.py sources, compiled sources locally (no archived executable). materialize.py reproduces all 28 exact public inputs, including original fresh-closed-cr-next and required new-open-significant-text/comment; add_controls.py adds 9 independent altered-label/ID ordinary fruit controls. 37 distinct configs; eight transactions each; file/text modes do not multiply counts. Same physical files in manifest read by both clients and both text APIs. SHA-256 files verified unchanged after both runs.

Native accepts 35/37; Rust accepts 27/37. Ordered file observations agree 29/37; text observations (origin excluded) agree 29/37. All within-engine file/text comparisons agree. Both reject open-following-rule and closed-malformed-following. Rust rejects eight native-accepted configs: new-open-significant-text, new-open-significant-comment, altered-text, altered-tab, altered-punctuation, altered-lf-text, altered-crlf-comment, altered-cr-comment. Bare EOF, padding-only, CRLF-only open controls agree.

Concrete original witnesses: native final tags are bytes `rambutan22" \tguava` and `rambutan23"\n# mango\r\n`, including quote/tab/CR/LF. Native IDs 315721/315722 and 315731/315732 observable on HEAD /quince, respectively; Rust file/text reject. Altered punctuation final tag is `nectarine2" .,:;!?`, not a new declaration. Full raw hex projections and error bytes are retained.

## Observations versus assertions

Raw native URI setup and phase returns all 1 (280 accepted transactions/mode); Rust phase results all Ok(Continue) (216 accepted transactions/mode). These raw return forms are not equated and do not by themselves imply a match. Public native tx.m_rulesMessages and Rust tx.messages() emitted ordered IDs/message/logdata/tag bytes and per-file source origins at every phase. Rust public label metadata is asserted equal to message metadata. Checker derives expected matching ordered IDs from declarations independently for each transaction at each phase, asserting method/URI hits, misses and repetition; asserts every native open suffix equals exact trailing source bytes; compares normalized records for all configurations. All checker assertions pass. This is an eight-case observed behavior mismatch, NOT 37 compatibility passes. Rejection rows are never executed.

Transactions: OPTIONS /pear; GET /pear; OPTIONS /pear; POST /pear; HEAD /quince; GET /quince; HEAD /plum; HEAD /quince. These separately distinguish method/URI argument order, unrelated hits and state isolation. Fresh ruleset per file, reused across eight distinct transactions. Host quince.invalid; connection 127.0.0.1:2083 -> 127.0.0.1:80; HTTP/1.1; response Content-Type text/plain; supplied response status 200. Empty bodies. Calls connection, URI(URI FIRST, method SECOND, version THIRD), request headers/body, response headers/body, logging. No intervention call or assertion about intervention status.

Normalization preserves FILE association and ordered LOAD, TX, COUNT, MSG, TAG, ORIGIN (file only), including duplicate tags. Text origins excluded because Rust text API carries none. Raw errors and returns retained separately. No timestamp/random ID normalization required. Reported mismatch set is measured, not an assertion that only those may differ after changes. Output values hex-encode literal bytes.

## Reproduction and environment

Restore source-only archive to /tmp/t2172-pairs. A separate clean local clone at measured SHA is required. Run `PRODUCT=/tmp/t2172-product EXPECTED_SHA=df1f3afd3ce20ed13b8778b11f9c1a025702f2bd bash /tmp/t2172-pairs/reproduce.sh`. Physical fixture files are included; do not regenerate between BEFORE and AFTER. Materializer/add_controls sources also reconstruct them. Do not change path without rebuilding manifest/hash records (file origin is compared literally).

Native build `g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib` passed. Locked Cargo public consumer builds/runs in file and text mode passed. Full versions, allowlisted build flags, Cargo.lock and source archive hash in versions.txt. Installed pkg-config and runtime report unmodified 3.0.17; official archive SHA matches Appendix A. No native modifications/instrumentation. Supplied optional-component configuration used; not a cross-build portability claim.

Build/test/Clippy/fmt tracked separately: consumer source build/run PASS; checker PASS; product regression tests NOT RUN; Clippy NOT RUN; formatting NOT RUN. No broad suite or startup run.

Limitations: finite ordinary ASCII fruit pass/log rules only. No claim about arbitrary trailing grammar, full compatibility, real policy/corpus, audit sinks, intervention behavior, network traffic, safety, performance or acceptance. AFTER pending concrete production-checkpoint request; preserved physical files and BEFORE records remain in /tmp/t2172-pairs across turns.
