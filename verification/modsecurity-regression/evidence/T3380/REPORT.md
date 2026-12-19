# T-3380 ordinary log predicate scoring evidence

The reviewed implementation commit `3b0fd8179d9c181c4abe1a7bf2c0604e61da91ab` exists in this checkout's object database and is an ancestor of the current branch. The current PR commit `3e1a4fd8adddd4368548f6ad8c5ba25b5fdd1eb4` retains its native-and-Rust common ordinary predicate path and tests; it adds no manifest change. No commits were reset or dropped.

## Provenance and reproduction

Built the replay executable with `cargo build -p modsec-reference-regression-replay --locked` (success). The first attempted output directory was created by `mktemp -d`; the harness correctly rejected an already-existing destination (`FileExistsError`). The successful run used a fresh non-existing pathname:

```sh
python3 verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-server-logs --rust target/debug/modsec-reference-regression-replay --output /tmp/t3380-paired-PRiptj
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
