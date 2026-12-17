# T-2299 combined paired author evidence: literal effect replay endpoint

Measured by participating Designer agent-5430; author evidence, NOT independent verification.
Actual task fork BEFORE: `34482c9ce239322e5d5be15df22922aa3a923cb2`.
Requested and verified detached AFTER4: `8ac2f84f654b7627d235856cfb6115441aec5de9`.
Earlier endpoint results remain separately labelled. This report supersedes AFTER3's unresolved literal-effects finding only for the measured scope.

## Findings

All seven fixtures now have identical complete ordered normalized public message observations, including phase snapshots and final later-TX observations: duplicate 3 records, literal 7, peach-bare 134, peach-literal 134, lychee-bare 134, lychee-literal 134, peach-plain 104 (650 records per engine; repeated snapshots are not unique events). Full postcondition assertions PASS, including previously failing literal multiplicity and reverse effect sequence. Negative, fresh-negative, method/URI and phase1 POST-absence controls PASS. No fixture/client changes or new broad measurement suite.

Exact public literal query PEACH,Peach retains `229110 ARGS_NAMES:PEACH=peach`, then `229111 ARGS_NAMES:PEACH`; reverse query retains `229110 ARGS_NAMES:Peach=peach` only, matching native. Exact duplicate retains229101 physical identity and229102 count5, not count1.

Literal mixed query PeAcH,PEACH,peach now yields later TX229202 `3|seed/ARGS_NAMES:peach/ARGS_NAMES:PEACH/ARGS_NAMES:PeAcH`; combined query/form adds peACH,Peach and later TX229232 is `5|seed/ARGS_NAMES:Peach/ARGS_NAMES:peACH/ARGS_NAMES:peach/ARGS_NAMES:PEACH/ARGS_NAMES:PeAcH`. Reverse input changes effect sequence correspondingly. GET/POST counts/order, retained physical identity, altered lychee labels, duplicate names and no-transform controls all agree in preserved matrices. Bare effects remain forward, literal effects reverse; single retained matching message is distinguished from repeated successful effects. BEFORE and earlier checkpoints remain available to show discrimination rather than assumed parity.

## Provenance and separate check outcomes

Turn-start /tmp was absent. Restored cumulative source-only artifact `a1b063f7-2d87-4b3e-a51f-e8985b4debef`, SHA256 `c7c1b97cf9b0ffd1e699dc49cad116725516bfe5840e866ed5f18e02ff6364c2`, into /tmp/pair2299. No inode-continuity claim. Both engines used identical shared physical restored rule/TSV files, unchanged during this run and byte/hash-identical to BEFORE. All seven native raw stdout files byte-identical to BEFORE. Native stderr contains ordinary fruit log messages and nondeterministic transaction IDs; preserved raw, not claimed byte-equal. No instrumentation or interventions.

- Scratch source clone checked exact requested commit and pristine status before adding public consumer only: PASS.
- Native source consumer compile `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`: PASS.
- Rust consumer build `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/pair2299/reproduction-target cargo build --locked -p modsec --example pair2299`: PASS, dev unoptimized+debuginfo,27.16s; normal cache reuse, not cache-free.
- `bash run.sh after4 /tmp/pair2299/reproduction-target/debug/examples/pair2299`: PASS, same seven shared physical fixtures.
- `python3 compare.py after4`: PASS, ordered normalization and controls; all equality observations true.
- `python3 assert_observations.py after4`: PASS, full previously failing checker unchanged.
- Input continuity and all seven native BEFORE stdout comparisons: PASS.
- Product tests, Clippy, formatting, coverage: NOT performed by Designer, author owns these. Primary /workspace untouched; no implementation edits or commits.

## Reproduction and limits

Fresh extraction: `SOURCE=/source/repository REVISION=8ac2f84f654b7627d235856cfb6115441aec5de9 ENDPOINT=after4 bash reproduce.sh`. It compiles supplied clients from source and uses the same physical files for both engines; output records regenerated with endpoint labels. Native installed unmodified v3.0.17 verified by pkg-config, runtime banner and installed/source-built library hash equality; allowlisted versions/flags/hashes in after4-versions.txt. Original public examples, exact-block hashes, unspecified historical conditions and BEFORE details are in REPORT.md and public-comment.md.

Normalization preserves transaction, phase, rule ID, message/data and order, decoding hex; raw phase/load return values remain separate and engine-specific numeric representations are not equated. Nondeterministic native log IDs are not part of message normalization. Only finite benign fixed ordinary fruit pass/log transactions; no general compatibility, security, safety, performance or independent-review claim. No network traffic, corpus, official suite or instrumentation. Archive excludes executables, clone/build directories and caches; no full environment collected.
