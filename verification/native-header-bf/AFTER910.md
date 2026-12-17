# Participating Designer final paired AFTER

Author-side evidence only, NOT independent review, verification or Safety evidence.

Measured exact production endpoint `9106747003a9bbd928d825d3a48e2490a566612d` in clean disposable source clone. This endpoint is now mounted in /workspace, so the offered patch artifact was not needed or applied. Product checkout untouched. Actual task fork/BEFORE remains `a683a0b49b3d601966665d8231bdf4dd13059903`. Earlier intermediate AFTER b313 records and findings remain historical, not overwritten.

## Measured results

48 Rust executions: normalized whole local Serial **46 equal, 0 different, 2 typed restrictions** against original unmodified installed v3.0.17 observations. Ordered B/F text payload comparisons have identical counts, not a claim of whole text framing parity. Native public in-memory versus physical local Serial observations remain 48/48 equal from original measurement. Original public_minimal example and twelve-distinct rehash controls now match, as do measured identical/case-changed repeats, request/response, renamed subset, no-repeat/collision, adjacent, one, empty and negative controls. All 48 ordered public rule-message lists and prelogging message counts match. Public numeric Native phase returns versus Rust Continue outcomes are recorded, not byte-equated. All rule loads accepted; Native positive count and Rust successful ruleset load are distinct representations.

Compared with original BEFORE: 23 different→equal, 23 equal→equal, 2 restriction→restriction. Compared with intermediate b313: 3 remaining twelve-distinct ordering differences→equal. Absent-response AFZ/ABFZ still has Native default F versus Rust typed MissingSectionFacts(F), not counted as compatible or an assertion pass. No interventions called. No official suite or product regression tests run. Observation comparisons are not product test results. Only finite fixed ordinary synthetic fruit-label pass/log inputs, no general cross-platform or all-input ordering guarantee.

## Actual reproduction

Extract source-only evidence into /tmp/t2205-paired. Input generation is unnecessary: use preserved input files. See BEFORE.md and REPRODUCE.md for original Native/BEFORE compilation. Raw historical Native and BEFORE records retain their original provenance. Actual final AFTER commands:

```
git clone --quiet --no-hardlinks /workspace /tmp/t2205-paired/after910-src
git -C /tmp/t2205-paired/after910-src checkout --quiet --detach 9106747003a9bbd928d825d3a48e2490a566612d
test "$(git -C /tmp/t2205-paired/after910-src rev-parse HEAD)" = 9106747003a9bbd928d825d3a48e2490a566612d
cd /tmp/t2205-paired
sha256sum -c input-sha256.txt
cp src/rust.rs after910-src/crates/modsec/examples/pair2205.rs
cargo build --locked -p modsec --example pair2205 --manifest-path after910-src/Cargo.toml >after910-build.stdout 2>after910-build.stderr
python3 src/run.py after910 /tmp/t2205-paired/after910-src/target/debug/examples/pair2205
python3 src/compare.py after910
python3 src/summarize910.py
sha256sum -c input-sha256.txt
```

Build: passed, locked development profile. 48 client invocations: completed. Comparison: 46 equal, 2 explicit typed restrictions. All 61 original SHA manifest entries verified before/after. Tests, Clippy and formatting: not run by Designer; author/reviewer responsibilities, separate from client build. Allowlisted versions/settings only in after910-environment.txt; no environment dump. No source instrumentation. Public clients and comparison source, inputs, exact raw records, normalized ordered observations and summary included. The summarizer explicitly parses Rust Option message formatting; semantic text and ordered IDs retained. Serial normalization substitutes only boundaries and leading timestamps; B/F ordered payload arrays retain header spelling, values, associations and order.

## Physical continuity deviation

/tmp/t2205-paired vanished again at turn resume. Restored previous combined source-only artifact ece523fc-6aa7-41d1-b1ba-b62e60148358 (SHA256 5495e8c3c769dc894ad56c56b88285863f682cbde5de1ef9ff9aa0438c9b432f) to same scratch path. All original manifest entries verified. This final AFTER uses those unchanged restored physical files throughout; original Native and BEFORE already used shared physical files. Continuous inode preservation across turns is unavailable and NOT claimed. Original measurements were not rerun merely for packaging. The repeat restoration limitation is expressly retained, not described as uninterrupted physical continuity.

No implementation edits, Git commits, safety work, network traffic or security testing by this Designer. Production exact endpoint asserted before adding only the temporary public-client example to the disposable clone. Source-only archive excludes cloned engine checkout, build artifacts and executable. Author owns bilingual product evidence and permanent regressions.
