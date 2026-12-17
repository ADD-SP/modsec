# T-2299 paired author-side evidence: repaired bare-name effects

Participating Designer agent-5430 performed this measurement. NOT independent evidence.

Actual task workspace.base BEFORE: `34482c9ce239322e5d5be15df22922aa3a923cb2`.
First AFTER: `85960e8460d106b0c3ca514b560ea8350ce82c86` (no observed repair).
Second AFTER, requested and verified detached endpoint: `6b14a9be0b692e12662a5f2ff27c51687d9ea1f4`.

## Observed results

All normalized ordered records agree between native and Rust for duplicate.conf (3 records per engine), peach-bare (134), lychee-bare (134), peach-plain (134). Equality includes retained messages, later-TX counters and sequence, phase/source availability, method/URI controls, altered labels, reverse ordering, duplicate physical names, query/body-only and mixed query/form inputs. Public duplicate exact now emits retained 229101 `ARGS_NAMES:PeAcH=peach` and later229102 `5` on both; fresh negative has no messages. BEFORE Rust emitted later229103 `1` instead. Mixed bare query phase1 count is3 and phase2 combined count5, ordered query then form physical names; retained context last successful name. Native outputs remain byte-identical to BEFORE in all seven configurations. Negative counter controls remain `0|seed`.

Separate literal configurations remain unequal and byte-identical to Rust BEFORE: exact public literal native retained PEACH, Rust PeAcH; reverse native Peach, Rust PeAcH. Literal native per-candidate effects run in reverse physical order, Rust still count1. This endpoint repairs bare multiplicity, NOT literal identity/multiplicity. Do not claim complete T-2299 parity.

## Executed commands and assertions, tracked separately

- Native fresh consumer compile: `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`: success.
- Rust scratch consumer build: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/pair2299/reproduction-target cargo build --locked -p modsec --example pair2299`: success, dev/unoptimized+debuginfo,19.27s. Clean disposable source clone verified before adding only public client example; routine cached build, not cache-free.
- Both client runs: `bash run.sh after2 /tmp/pair2299/reproduction-target/debug/examples/pair2299`: success. Same physical restored conf/TSV files on both sides. No rule/input edits.
- `python3 compare.py after2`: success; writes all raw-derived normalized records and comparison. Negative, method/URI and phase1-POST absence controls pass.
- Preserved full-completion checker `python3 assert_observations.py after2`: FAIL at Rust literal229202, `1|seed/ARGS_NAMES:PeAcH` vs count3/reverse-order. Bare explicit assertions preceding this point passed; later statements were not reached.
- Separate scope checker `python3 check_bare_checkpoint.py`: PASS; input hash continuity, all native raw stability, all four bare/plain normalized pairs equal, all three literal Rust raw files unchanged. This does not weaken the retained full-completion checker or claim literal parity.
- Product tests, Clippy, formatting, coverage: NOT run by Designer; author owns them. No product edits, commits, instrumentation, interventions, security inputs or traffic.

## Reproduction / provenance

`SOURCE=/source/repository REVISION=6b14a9be0b692e12662a5f2ff27c51687d9ea1f4 ENDPOINT=after2 bash reproduce.sh` builds both clients, runs both engines, normalizes and exits1 at the known unresolved literal assertion. Use a fresh extraction directory so disposable clone name is unused. `python3 check_bare_checkpoint.py` checks this measured bare checkpoint alongside bundled BEFORE/first-AFTER records.

Read REPORT.md for exact public example provenance, interfaces, detailed BEFORE and limitations; AFTER-REPORT.md preserves first-AFTER failure. All are cumulative evidence, not repeated endpoint claims. Library version/source hashes and allowlisted compiler/configuration observations are in after2-versions.txt. Raw MSG fields are hex; normalization decodes semantic message/data and preserves transaction labels, phases, IDs and ordering; it does not compare engine-specific return number representation as equal bytes. Public phase return records remain in raw files.

Physical continuity limitation: /tmp files were again absent at turn start. Restored original combined source-only artifact `0da1995d-07cb-47c3-b3f4-17b128de8a01` SHA256 `86a54218a28cba0cecc953157f3fcb182be3680d4f6c2b4c7d4a886d9e139e8a`. There is no cross-turn inode continuity claim. Both current clients use identical shared physical files, byte-identical to prior input hashes. Scope finite ordinary synthetic fruit pass/log, public interfaces only; not general compatibility or independent validation. Archive excludes compiled binaries, source checkout, cache and environment dump.
