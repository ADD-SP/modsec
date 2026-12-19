# T-3380 ordinary log predicate scoring evidence

## Current-head paired rerun (2026-12-19)

Reproduced the actual ordinary-server-log selection on current source HEAD
`69338149eb9026cf78540ce87d2ca6471a7c3ed4` with the command recorded verbatim
in `manifest.json` (the Rust executable was built with
`cargo build -p modsec-reference-regression-replay --locked`). The run uses the
unmodified `/usr/local` ModSecurity 3.0.17 library; the manifest records
`native_version: 3.0.17`, the binary linkage and all source/binary hashes. The
tool returned 1 because five original Rust assertions failed; that outcome is
retained rather than treated as infrastructure failure or suppressed.

The run attempted six selected original REG records and preserved the full
780-row inventory: native original assertions were 6 passed; Rust were 1
passed and 5 failed. Results remain top-level `held` because full compatibility
is not established. The six IDs and both raw endpoint responses are in
`results.jsonl`; the generated invocation/environment and per-side counts are
in `manifest.json`; isolated inputs/effects are in `isolation.json`. The six
records are three `misc-escaped-quote-after-macro-expansion.json` occurrences
(#1–#5 total, four Rust failures and one pass) and
`variable-REQUEST_METHOD.json#1` (Rust failure). The inventory holds remain
770 not selected, 4 requiring forbidden external-resource traffic, and 6
partial-observable pairs. **Zero of the 62 T-3341 adapter-limitation holds are
claimed resolved by this run.** The current predicate family observes actual
ordinary `message`/`data` fields; it does not synthesize rendered output or
convert unavailable fields into negative matches. The old `paired-*` files
below are retained as prior run archives and are not substituted for the
current-head run.

The reviewed implementation commit `3b0fd8179d9c181c4abe1a7bf2c0604e61da91ab` exists in this checkout's object database and is an ancestor of the current branch. The current PR commit `3e1a4fd8adddd4368548f6ad8c5ba25b5fdd1eb4` retains its native-and-Rust common ordinary predicate path and tests; it adds no manifest change. No commits were reset or dropped.

## Provenance and reproduction

Built the replay executable with `cargo build -p modsec-reference-regression-replay --locked` (success). The first attempted output directory was created by `mktemp -d`; the harness correctly rejected an already-existing destination (`FileExistsError`). The successful current-head run used a fresh non-existing pathname:

```sh
python3 verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-server-logs --rust target/debug/modsec-reference-regression-replay --output /tmp/t3380-review-ZiLp
```

The harness exited 1 because original Rust assertions failed; this is a scored test failure, not evidence of a harness success. It did execute six selected original pairs, retained the complete 780-row original inventory, and captured raw records. Native assertion outcomes: 6 passed. Rust: 1 passed, 5 failed. Inventory holds: 770 not selected, 4 requiring forbidden external-resource traffic, and 6 partial-observable pairs (full compatibility remains held). Exact source records, original expected objects, outputs, predicates, and per-side observations are in `paired-results.jsonl` and `paired-isolation.json`; the harness-generated manifest is `paired-manifest.json`.

This is actual evidence from `/opt/modsecurity-3.0.17` and the built Rust binary, not a statement that all 62 adapter holds were resolved. It records only what the ordinary-log-screened run exercised. The raw manifest includes runtime `whoAmI()` version, linkage, build/environment metadata and hashes; no modified native build is used. Unavailable channels remain unavailable, not fabricated empty logs.

## End-to-end channel controls

`test_original_method_record_really_runs_both_apis` now invokes the real paired
replay with `ordinary_observations=True` on unchanged
`variable-REMOTE_ADDR.json#1` from the pinned v3.0.17 regression tree. The
original expected object is scored unchanged on both endpoints. The test then
scores a positive predicate (the first line actually captured by that endpoint)
and a deliberately absent negative predicate on each real channel. The same
test preserves the measured original mismatch: native's original debug
predicate passes while the bounded Rust debug channel fails it. The adjacent
ordinary-message test runs both real APIs, uses captured empty versus removed
channel observations to check negative versus held, and never treats either KAT
as a compatibility or Gap-closure claim.

Reproduce the integration controls with
`python3 -m unittest discover -s verification/modsecurity-regression -p test_paired.py`.
These controls establish real-harness predicate plumbing and unavailable versus
empty behavior; they are not a new six-original full rerun, do not change any
original input/expectation, and resolve zero of the 62 T-3341 holds. The five
Rust original failures and the one Rust pass remain as recorded above. Existing
paired raw artifacts are historical run outputs and are not retroactively
relabelled as current-head evidence.

## Review response: traceable six-record evidence

The exact current-head rerun above produced `paired-results.jsonl` (780 records; all raw endpoint transcripts retained) and `six-paired-trace.json` (a compact indexed view of exactly six executed cases). Each trace entry keys the original `case_id`, source SHA, ordinal, unchanged input and expected object, per-side assertion status, per-assertion expected/observed/outcome and predicate result, plus native/Rust command and raw stdout/stderr. The top-level `held` is the separate overall compatibility disposition, not the endpoint assertion outcome. `paired-manifest.json` and `paired-isolation.json` are generated by that same run and are the provenance and input/effects records; all three identify current HEAD `69338149eb9026cf78540ce87d2ca6471a7c3ed4`.

Verified extraction: six unique identities, native 6 passed; Rust 1 passed/5 failed. This does not resolve any adapter hold. The exact run exited 1 on Rust assertion failures.

## Exact integrated-head rerun (2026-12-19)

After integrating main (`431dbfee7f61d6a6b1f8ca60e8efbae5c8a39d7d`), rebuilt and reran the paired harness at source revision `a3c8643824232985101dc886d8055811768600ec`. Exact generated invocation, compiler/environment/source/binary hashes and counts are in `current-manifest.json`; raw full inventory output and input/effect captures are in `current-results.jsonl` and `current-isolation.json`. The manifest binds the executable SHA-256 `666af3b09875d0c464a5c1ea88430eb844ad3c3838285a9f284d41683b1181ef` and records native v3.0.17. Six cases ran: native 6 passed, Rust 1 passed/5 failed; inventory holds 770 not selected, 4 external-resource cases and 6 partial-observable cases. Zero adapter holds resolved. The prior run sections above describe their own historical run and must not be read as current-run provenance.

Reproduction: `cargo build -p modsec-reference-regression-replay --locked`, then execute the `command` array in `current-manifest.json` after replacing its ephemeral output directory with a new nonexistent path. The runner's nonzero assertion outcome is preserved; no failures were suppressed.
