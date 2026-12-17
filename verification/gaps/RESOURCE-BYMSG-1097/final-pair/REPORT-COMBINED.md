# T-2302 participating Designer BEFORE / AFTER

Author-participating measurement, NOT independent review or verification. No product edits.

## Provenance

BEFORE actual task workspace.base and source-built endpoint: `3e04e6f60abf89b8cf7824055f16b93b424ac3d4`.
AFTER requested production checkpoint and verified disposable endpoint: `b2ea7d3dbde5ea082158e2f2ad1cdcb103b29375`.
Both builds use preserved client.rs as disposable modsec example, Cargo.lock unchanged, locked debug profile with available cache. AFTER source clone initially clean; only added scratch consumer example and target output. Native client rebuilt with public C++ interfaces against pkg-config installed unmodified 3.0.17. Original BEFORE evidence retained unchanged except regenerated aggregate JSON/comparison. Native AFTER raw files are separately named.

Cross-turn physical continuity LIMITATION: runtime /tmp was recreated before this AFTER turn. Exact prior physical files therefore unavailable. Restored source-only BEFORE artifact `17239f5f-b747-4f02-ae57-5ef021db2224` (archive SHA256 f67f7c7048d3a48185a70c0a18634fae9f527513977b7e77f04a227e708b14b9), verified all original input SHA256 values, did NOT run generate.py. Native AFTER and Rust AFTER both read SAME restored physical fixtures and TSV. Device/inode records unchanged throughout AFTER run. Do not claim inode continuity across turns; archived original inode records remain available. Native rerun normalized records equal native BEFORE for all seven configurations, including all phase return rows and ordered messages.

## Observed results

Seven configurations each execute eight ordered transactions after acceptance, 112 Rust phase calls all Ok(Continue); native connection/URI/header/body all return 1. BEFORE Rust rejected all six update configurations; header-only accepted and matched native.

AFTER loads all seven. Header-only, inexact-case selector, missing-member-label configurations have exact ordered message parity. All four positive additions (quoted, bare, phase2, altered label) still differ observably:

1. MATCHED_VAR_NAME/logdata omits collection qualification: native `RESOURCE:pear-basket::::pulp`, Rust `RESOURCE:pulp`; native unbound `RESOURCE:::::pulp`, Rust `RESOURCE:pulp`. Altered peel label confirms not literal pulp handling. Subsequent TX.name exposes same discrepancy, not merely engine wording.
2. Both original header and additional named RESOURCE match pear: native later TX.hits=2, Rust TX.hits=1. Both retain one rule93104 message and last RESOURCE metadata; later rule93105 exposes distinct action execution counts. Original-only and addition-only count1, changed fruit and missing-member count0 agree. Named and unbound retained values remain observable on subsequent transactions.

See raw/ files (unmodified stdout/stderr), normalized.json (tab-delimited ordered public messages/phase rows, NO substitutions), assertions.json (load/parity/native expected assertions), after-observations.json (paired unequal rows) and after-assertions.json (explicit Rust expected-result assertions). Compatibility failures are not converted into assertion passes. Positive both-count/name assertions fail while normal and negative checks pass. No original historical exact-byte public counterexample exists in cited prose; reconstructed fixtures and public full-body hash described in REPORT-BEFORE.md.

## Reproduction and limits

Follow REPRODUCE.md with AFTER endpoint above; native compile `c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native`; Rust build `cargo build -p modsec --example t2302_pairs --locked`. From fixture root, loop fixtures/*.conf invoking `./native "$f" fixtures/inputs.tsv` and `after/target/debug/examples/t2302_pairs "$f" fixtures/inputs.tsv`; save native-after/rust-after raw names. `python3 compare.py; python3 summarize_after.py` rebuilds normalized comparisons/assertions. Never use archived binaries. Versions/settings allowlisted in versions*.txt; build logs separate. No full environment collected.

Only ordinary finite isolated synthetic fruit pass/log rules and public APIs. No instrumentation, interventions, network traffic, credentials, security research, corpus/scenario/official suites or safety work. No claim of full compatibility. Product tests, build/Clippy/fmt and regression ownership remain author-side; this Designer only built consumers and measured fixed inputs. Identified observable failures require author disposition; no Gap closure asserted. Parent BEFORE report limitations remain applicable.
