# Random differential verification (prototype)

This verification-only Python tool has no dependency from production crates. It generates a deterministic subset of SecLang rules with synthetic request input, and speaks JSON Lines to two persistent workers (one process per batch). Each request contains the complete rules/configuration/initial state/transaction. Workers must emit one JSON result per request, covering the observable projection they implement. The harness compares results, retains raw and normalized values, and records a manifest.

## Run

```sh
python3 -m unittest discover -s verification/random-verification -p 'test_*.py'
python3 verification/random-verification/random_verify.py --seed 42 --count 200 \
  --sha "$(git rev-parse HEAD)" --native 'path/to/native-worker' \
  --rust 'path/to/rust-worker' --output /tmp/random-manifest.json
```

Workers are long-lived stdin/stdout JSONL programs. This repository currently does not provide those batch workers; the harness is not yet a formal comparator. `--seed` must be randomly selected per formal round; keep it, corpus and manifest private until that round closes. Do not use historical cases to meet a fresh-round count. Preserve manifest and its raw outputs as protected artifacts.

## Design and limitations

The generator uses a fixed-seed Python PRNG, has a small hand-authored grammar fragment (SecRule, scalar variables, four operators, three transformations, basic actions) plus malformed mutations. It is not a complete transcription of the v3.0.17 grammar and does not yet cover chains, collections, response/config variants, expiry or multi-transaction persistence. Expand against the original v3.0.17 grammar before formal use. Dedupe key hashes canonical rules, config, initial state and transactions together. One paired case counts once; load and execution are not separate counts. Cases with worker failure do not count; a normalization of complete 5.3 logs/outcomes must be implemented in workers before counting. Harness normalization sorts mapping keys, preserves list order, masks only named volatile fields, and maps transaction IDs in traversal order. Review this policy against each worker schema.

The reducer uses deterministic line-based delta debugging, accepting a candidate only when the caller's replay predicate equals the expected mismatch signature. The caller must persist replay inputs/command and ensure same normalized differing field. Reports include generated/deduplicated/completed/failed counts, feature coverage, timings, throughput and corpus hash. Throughput is a pilot estimate only; run on representative workers and fixed hardware for a 100M projection. The output includes corpus keys and cases and therefore is confidential until round close.

## Section 6.4 inventory

No Rust, FFI, `unsafe`, or `unsafe impl` code is added by this prototype. Python orchestration invokes external worker commands; it does not implement an FFI boundary.
