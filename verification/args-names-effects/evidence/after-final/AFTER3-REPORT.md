# T-2299 paired author-side evidence: literal physical identity checkpoint

Participating Designer agent-5430 measured this evidence; NOT independent verification.
BEFORE actual task workspace.base: `34482c9ce239322e5d5be15df22922aa3a923cb2`.
Requested AFTER3, verified detached source HEAD: `841dfa4f4fc3eca98c52da7961f63ed327d7e573`.
Earlier AFTER endpoints and their failures remain separately labelled, not claimed as this endpoint.

## Observed results

Exact public duplicate.conf and literal.conf now have complete ordered-message parity (3 and7 records respectively), including reverse source order and fresh negative controls. Duplicate exact:229101 `ARGS_NAMES:PeAcH=peach`, then229102 `5`. Literal exact:229110 `ARGS_NAMES:PEACH=peach`, then229111 `ARGS_NAMES:PEACH`. Literal reverse:229110 `ARGS_NAMES:Peach=peach` only. Negative/fresh-negative emit no messages in those public files. BEFORE Rust duplicate count was1 and literal retained context was selector spelling PeAcH.

Bare peach/lychee and no-transform matrices retain complete ordered-record parity (134/134/104 records). All retained matching-message contexts now also agree throughout both literal altered-label matrices, including reverse, repeated names, query-only, form-only and mixed source cases. However literal effect multiplicity/order remains unequal. In peach-literal mixed phase1, later TX229202 is native `3|seed/ARGS_NAMES:peach/ARGS_NAMES:PEACH/ARGS_NAMES:PeAcH` versus Rust `1|seed/ARGS_NAMES:PeAcH`; phase2 combined TX229232 native `5|seed/ARGS_NAMES:Peach/ARGS_NAMES:peACH/ARGS_NAMES:peach/ARGS_NAMES:PEACH/ARGS_NAMES:PeAcH` versus Rust `1|seed/ARGS_NAMES:PeAcH`. Lychee equivalents also differ. Native literal effects run reverse physical order; Rust still retains only one effect. Thus physical identity is repaired in measured scope, literal multiplicity is NOT. No overall T-2299 completion claim.

All seven native raw files are byte-identical to BEFORE. All physical rule/TSV hashes match BEFORE and match before/after this run. Both clients used the same shared physical restored files. Turn-start /tmp was absent: restored cumulative artifact `6e585126-3fa1-4a8d-9c47-654aa0c8458c` SHA256 `cf8585e178629cd6ce198920ec4f2f64c34fa1dace002721432e24f104f39750`. No cross-turn inode-continuity claim.

## Commands and separate outcomes

- Native consumer compile `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`: PASS.
- Rust scratch consumer `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/pair2299/reproduction-target cargo build --locked -p modsec --example pair2299`: PASS, dev unoptimized+debuginfo,22.36s. Clean source clone, verified exact HEAD and no pre-client changes; cached routine build, not cache-free.
- `bash run.sh after3 /tmp/pair2299/reproduction-target/debug/examples/pair2299`: PASS, both engines, all shared fixtures.
- `python3 compare.py after3`: PASS, raw-derived normalization and controls (negative, method/URI and phase1 POST absence). Equality reported separately.
- Preserved `python3 assert_observations.py after3`: FAIL at Rust literal229202 count1 versus3/reversed physical sequence. Earlier bare assertions passed; later assertions not reached.
- `python3 check_identity_checkpoint.py`: PASS scoped input continuity/native stability, public examples+bare/plain parity and all literal retained-message-context parity. Does not waive full-completion failure.
- Product tests/Clippy/formatting/coverage: NOT run by Designer; author owns these. No implementation changes or commits, no instrumentation, interventions, traffic or security scenarios.

## Reproduction and limitations

Fresh extraction: `SOURCE=/source/repository REVISION=841dfa4f4fc3eca98c52da7961f63ed327d7e573 ENDPOINT=after3 bash reproduce.sh`. Known exit1 from unresolved literal effects assertion; comparison/raw output remains available. Then `python3 check_identity_checkpoint.py` verifies scoped claims against preserved BEFORE. Reproduction compiles sources, not archived executables.

See REPORT.md for public-comment exact-block provenance, unspecified historical details and BEFORE. after3-versions.txt records allowlisted versions, source/library hashes, flags and endpoint. Native unmodified installed v3.0.17 public processURI(uri,method,version), tx.m_rulesMessages; Rust public tx.messages(). Raw phase/status records retained; normalization decodes hex message/data and preserves phase/transaction/id/order, not engine-specific return-number representation. Only finite benign fruit pass/log synthetic examples measured, no general compatibility or independent claim. Archive excludes binaries, checkout/build directories, caches and full environment.
