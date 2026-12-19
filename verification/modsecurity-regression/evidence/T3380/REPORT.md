# T-3380 ordinary log predicate scoring evidence

The reviewed implementation commit `3b0fd8179d9c181c4abe1a7bf2c0604e61da91ab` exists in this checkout's object database and is an ancestor of the current branch. The current PR commit `3e1a4fd8adddd4368548f6ad8c5ba25b5fdd1eb4` retains its native-and-Rust common ordinary predicate path and tests; it adds no manifest change. No commits were reset or dropped.

## Provenance and reproduction

Built the replay executable with `cargo build -p modsec-reference-regression-replay --locked` (success). The first attempted output directory was created by `mktemp -d`; the harness correctly rejected an already-existing destination (`FileExistsError`). The successful run used a fresh non-existing pathname:

```sh
python3 verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-server-logs --rust target/debug/modsec-reference-regression-replay --output /tmp/t3380-paired-PRiptj
```

The harness exited 1 because original Rust assertions failed; this is a scored test failure, not evidence of a harness success. It did execute six selected original pairs, retained the complete 780-row original inventory, and captured raw records. Native assertion outcomes: 6 passed. Rust: 1 passed, 5 failed. Inventory holds: 770 not selected, 4 requiring forbidden external-resource traffic, and 6 partial-observable pairs (full compatibility remains held). Exact source records, original expected objects, outputs, predicates, and per-side observations are in `paired-results.jsonl` and `paired-isolation.json`; the harness-generated manifest is `paired-manifest.json`.

This is actual evidence from `/opt/modsecurity-3.0.17` and the built Rust binary, not a statement that all 62 adapter holds were resolved. It records only what the ordinary-log-screened run exercised. The raw manifest includes runtime `whoAmI()` version, linkage, build/environment metadata and hashes; no modified native build is used. Unavailable channels remain unavailable, not fabricated empty logs.

## Limits / required KAT follow-up

The existing `test_paired.py` controls exercise positive, negative, empty and unavailable observations but use injected observations and a Python substring matcher. They are not real-harness channel KATs. The original run above has genuine endpoint outcomes but is not an independent harness-level KAT for both positive and negative channel predicates, and the six results remain partial. No such KAT or broader claims are made here. The channel-level required test still needs a source-driven original REG harness execution with unchanged source inputs/assertions and discriminating positive/negative plus empty/unavailable outcomes.
