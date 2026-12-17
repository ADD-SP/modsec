# Production paired AFTER — participating author evidence, NOT independent

Measured BEFORE: actual task workspace.base 713dbad0855feb7da2ac977645851fe366d9b4f7.
Measured production AFTER: 5d5dc177afb50ff54e58a169339b28bdd38bed84, requested by agent-5070.
Clean disposable local shared clone /tmp/t2136-after; exact HEAD asserted before building. No production edits/commits. Only standalone public-API example copied into disposable clone. Primary /workspace remains clean at exact AFTER SHA. Product change path listing in after-delta-paths.txt (source_map and shared rule_origin tests only).

Preservation: /tmp from previous turns was reset. Restored original source-only BEFORE archive b01cdadb-9a7c-4025-bcbf-d2f30dca7ff4, SHA256 c205ab5ce8cd58d0f94dd750b42c39169c2547c9274714684d59311cfcf6f596, to original /tmp/t2136-pair path. Existing physical fixtures were NOT regenerated, edited, translated or copied separately for the two clients. Every fixture hash verified before and after AFTER. Original native.raw/native.err and BEFORE raw/build results retained unchanged. No new native run required/performed: this combines previously source-built, unmodified installed v3.0.17 measurements on these exact bytes with new Rust production AFTER on same preserved files. Input bytes, lengths, SHA256, physical lines in physical.json and fixtures.sha256; source JSON is descriptive, physical files authoritative.

## Actual observations, distinct from assertions

53 finite reporting rows (15 actual public fresh configurations +38 related controls; not randomized counts):

| Observable | BEFORE | AFTER | Native |
|---|---:|---:|---:|
| Accepted rows, both Rust public load paths |30|46|50|
| Complete ordered normalized file/message/tag/origin agreement |33/53|49/53|reference|
| Fresh public15 accepted |7|8|12|
| Fresh public15 agreement |10/15|11/15|reference|

All 16 scoped closed-tag CR differences resolved, including padded/repeated/mixed terminations and EOF controls, individually identified in comparison.json. Original fresh-closed-cr-next now accepts and retains IDs213001,213002,213003 in order with original tags, messages and source path/line at every observed phase; no lost following rule or label. Unpadded fresh-closed-cr EOF remained accepted on both. Three original paired rejections (fresh-open-next, fresh-apostrophe, fresh-percent) remain rejected. Four distinct open/no-outer/text/comment residuals remain unchanged: fresh-no-outer, fresh-text, fresh-comment, fresh-min-comment. They are NOT claimed fixed and are not silently counted compatible.

All admitted rows passed source-declaration ID/order/count and fresh transaction assertions; text/file load observations agree (text origin excluded). KAT counts [2,1,2,1] confirm processURI(uri,method,version) order. Native host returns 1; Rust returns Ok(Continue); representation not equated numerically. Native public tx.m_rulesMessages and Rust tx.messages() observed at all six stages for independent OPTIONS,GET,OPTIONS,POST /pear transactions. Raw output, errors (hex), ordered normalized records and comparison retained. Native runtime identity ModSecurity v3.0.17 (Linux). Normalization described in original REPORT.md; it does not discard message, tag, order or physical source line differences.

## Commands and check scope

AFTER build/run PASS separately for both commands in reproduce-after.sh: stable cargo run --locked -p modsec --example t2136_pair, RUSTFLAGS=-D warnings, isolated fresh target directory /tmp/t2136-after-target, default features, file then text. Build logs retained. Fixture hash check PASS before/after. Source-observation assertion check PASS (check.py). No cargo test, Clippy, formatting, coverage, safety or full workspace check run in this measurement turn; no claim thereof. Reused native/BEFORE build records remain valid for original recorded revisions. Allowlisted versions/settings in versions.txt and after-versions.txt; no environment dump.

Reproduce fresh: extract combined source-only archive to /tmp; git clone --shared --no-checkout /workspace /tmp/t2136-after; git -C /tmp/t2136-after checkout --detach 5d5dc177afb50ff54e58a169339b28bdd38bed84; PRODUCT=/tmp/t2136-after bash /tmp/t2136-pair/reproduce-after.sh. Use a source repository containing exact commit. For native/BEFORE rebuild, original reproduce.sh commands are preserved in REPORT.md; compile native.cpp with pkg-config modsecurity and never run archived executables (none included). Do not regenerate fixtures for paired reproduction.

## Limits

Author/design evidence, not independent §5.1 verification or review. Exact measured production commit only; any later evidence-only head needs production-tree equality verification by author. No instrumentation, product change, safety testing, intervention calls, traffic, credential access, real policies, corpus or scenarios. Finite ordinary fruit pass/log examples only. No claim for open-text/comment forms, other directives, arbitrary tag positions, continuation-fragment CR boundaries, quoted-field CR, audit logs, captures or persistent state. See original REPORT.md for BEFORE provenance and below-scope omissions. Source-only bundle screened: clients, input files, commands, version allowlist, physical identities and ordinary synthetic raw/normalized output only; no binaries, target artifacts, process environment or credentials.
