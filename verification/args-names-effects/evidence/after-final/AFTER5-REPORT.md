# T-2299 current-head paired author evidence

Measured by participating Designer agent-5430; author evidence, NOT independent verification.
BEFORE actual task workspace.base: `34482c9ce239322e5d5be15df22922aa3a923cb2`.
Requested and verified detached AFTER5: `2b0db2f72f6ae9bd78116786933b6357b31c79bf`.

## Actual outcomes

All seven preserved fixtures match installed unmodified v3.0.17 in complete ordered normalized public message observations: duplicate 3, literal 7, peach-bare 134, peach-literal 134, lychee-bare 134, lychee-literal 134, peach-plain 104 records per engine (650 total; phase snapshots are not unique events). Full unchanged explicit postcondition assertions PASS, including literal reverse effect ordering, successful-candidate multiplicity, retained original identity, later TX values, altered labels, duplicate names, query/form/combined coverage, negative/fresh-negative, method/URI and phase1 POST-absence controls. Equality is separately asserted, not inferred from a successful comparator exit. No broader parity claim.

Native raw stdout for all seven fixtures is byte-identical to BEFORE. Rust raw stdout for all seven fixtures is byte-identical to AFTER4. Shared input hashes equal BEFORE and remain unchanged during this run. Native stderr contains ordinary fruit logs and nondeterministic IDs; retained raw, not asserted byte-identical. Earlier reports retain discriminating BEFORE differences and earlier endpoint results; AFTER4-REPORT.md details now-confirmed observations, not a substitute for this execution.

## Provenance and separate checks

Turn-start /tmp/pair2299 was absent. Restored cumulative source-only artifact `043cfc9a-c016-437e-bc0a-7d490651ff81`, SHA256 `b38602fdaa258baaaaeea113556221bd3f338e8d44e5f3c3090380fc9fb49b52`. No inode-continuity claim. Both clients opened identical shared physical restored rule/TSV files, hash-identical to BEFORE. Neither fixtures nor clients changed. Product workspace untouched; no implementation commits.

- Source checkout: fresh disposable shared clone, detached exact requested SHA, pristine before adding supplied public API consumer: PASS.
- Native consumer source compile: `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`: PASS.
- Rust consumer source build: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/pair2299/reproduction-target cargo build --locked -p modsec --example pair2299`: PASS, dev unoptimized+debuginfo, 25.85s; standard build caches, not cache-free.
- `bash run.sh after5 /tmp/pair2299/reproduction-target/debug/examples/pair2299`: PASS.
- `python3 compare.py after5`: PASS; all seven observed equal; controls PASS.
- `python3 assert_observations.py after5`: PASS, unchanged full checker.
- Input continuity, all-seven equality, native BEFORE stability and Rust AFTER4 stability: separately asserted PASS.
- Product tests, Clippy, formatting, coverage: NOT run by Designer; author owns them.

## Reproduction, versions and limits

Fresh archive extraction: `SOURCE=/source/repository REVISION=2b0db2f72f6ae9bd78116786933b6357b31c79bf ENDPOINT=after5 bash reproduce.sh`. Source clients compiled anew; no archived executables used. Full commands/build log, raw records, normalized records, comparisons, assertions and scoped versions/hashes retained. `after5-versions.txt` records allowlisted compiler/runtime versions, flags, Linux architecture and matching installed/source-built native library hashes. Native banner and pkg-config identify v3.0.17. Original exact public examples, block hashes and historical unspecified conditions remain in REPORT.md/public-comment.md.

Normalization decodes hex and preserves transaction, phase, rule ID, message/data and order. Raw engine-specific load/phase returns are retained, not numerically equated. Nondeterministic native log IDs excluded from message normalization. Only finite local synthetic ordinary fruit pass/log inputs; no network traffic, scenarios, corpus, official suite, intervention calls, instrumentation, safety or security research. No general compatibility, performance, safety or independent-review conclusion. Archive source-only: excludes executable, checkout/build directories and caches; no full environment collection.
