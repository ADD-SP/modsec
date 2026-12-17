# T-2299 paired author-side comparison: first production checkpoint

Measured by participating Designer agent-5430; NOT independent verification.

BEFORE: actual workspace.base `34482c9ce239322e5d5be15df22922aa3a923cb2`.
AFTER: requested production checkpoint `85960e8460d106b0c3ca514b560ea8350ce82c86`.
Detached disposable source clone endpoint verified before adding only a temporary public client example. Product checkout untouched. See REPORT.md for original public example provenance, full BEFORE findings, controls, interfaces and limitations; those limits apply unchanged here.

## Findings

**The first checkpoint does not fix any observed difference on these preserved inputs.** All fourteen raw ordered output files (7 native and 7 Rust) are byte-identical to their respective BEFORE files; all seven normalized pairs are unchanged. `check_after_checkpoint.py` explicitly asserts this and input-hash continuity. Native remains v3.0.17.

Public duplicate.conf 229100–229103: native retained message 229101 `ARGS_NAMES:PeAcH=peach`, then 229102 data `5`; Rust retained same match context, then 229103 data `1`. Exact public negative remains without retained messages. These are actual outcomes, not expected output substituted by the client.

Bare mixed phase1 later-TX rule229202: native `3|seed/ARGS_NAMES:PeAcH/ARGS_NAMES:PEACH/ARGS_NAMES:peach`; Rust `1|seed/ARGS_NAMES:peach`. Phase2 rule229232: native `5|seed/ARGS_NAMES:PeAcH/ARGS_NAMES:PEACH/ARGS_NAMES:peach/ARGS_NAMES:peACH/ARGS_NAMES:Peach`; Rust `1|seed/ARGS_NAMES:Peach`. GET/POST, reverse, duplicate-name and altered-label records remain as BEFORE (see after.summary.txt and full ordered normalized/raw records). Retained bare messages still agree; this is not effect-count parity.

Literal behavior was outside this first coherent fix, and remains different as separately disclosed: public literal exact native context PEACH, Rust PeAcH; reverse native Peach, Rust PeAcH. Full matrix literal order/count remains different. No claim that this checkpoint attempted or resolved literals.

No-transform bare records agree across engines. Negative/fresh-negative counters remain `0|seed`; method/URI and phase1 POST-absence controls pass. All seven files accepted by each client; all phase calls return success in each engine's own public representation.

## Commands and outcomes (separate)

- Native consumer compile: `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native`: success, freshly compiled from source.
- Rust consumer build at exact AFTER: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/pair2299/reproduction-target cargo build --locked -p modsec --example pair2299`: success, 21.58s, normal reused caches (not cache-free claim).
- Execution: `bash run.sh after /tmp/pair2299/reproduction-target/debug/examples/pair2299`: success, both engines read same physical restored rule and TSV files.
- Normalization/comparison `python3 compare.py after`: success; observations show unequal behavior for six transformed configurations, equality for peach-plain; negative/URI/method/phase1 controls pass.
- Intended completed-fix assertions `python3 assert_observations.py after`: **FAIL**, first failed assertion Rust bare rule229202 `1|seed/ARGS_NAMES:peach` rather than count3/source-order sequence. Failure traceback retained in after-build-run.log. This checker also expects literal parity later; those statements were not reached and are not claimed executed.
- Separate continuity assertions `python3 check_after_checkpoint.py`: PASS, raw and normalized outputs unchanged BEFORE/AFTER, all input hashes unchanged. This asserts an observed failed-fix state, not parity.
- Product tests, Clippy, formatting, coverage: NOT run by Designer (author owns them).

`SOURCE=/path/to/repo REVISION=85960e8460d106b0c3ca514b560ea8350ce82c86 ENDPOINT=after bash reproduce.sh` rebuilds both clients, runs records and comparison, then exits 1 at the preserved parity assertion. `python3 check_after_checkpoint.py` checks observed continuity with bundled BEFORE records.

## Physical continuity / environment

On this resumed turn /tmp/pair2299 was absent again. Restored source-only BEFORE artifact `1441de93-5ed0-420d-b8ed-8e33f4412e31` (sha256 e07e333ef1b2c23635b8aecd596f0d6272bfb539ae6d10a94630b7c601776c9c). No claim of inode continuity across turns. AFTER native and Rust consumed the same restored physical files, byte-identical to BEFORE hashes. Scripts, configs and TSVs were not edited for AFTER. Same allowlisted compiler/runtime/architecture and original-library hashes as BEFORE recorded in after-versions.txt. No environment dump, archived binaries, source checkout or cache included. Source-only bundle includes clients, exact inputs, public provenance, raw/normalized records and commands. No instrumentation or network traffic.
