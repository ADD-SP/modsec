# Ordinary literal combined-query TX replay

Scope: offline fresh in-memory GET transactions, inert garden labels, valid Host header, ordinary positive phase-1 `@contains pea`, `t:none`, pass/log. No security scenarios, traffic, detector tests, instrumentation or alternate native implementation. Each target loads the same rules once and reuses them across ten independent transactions.

Baseline: ef0004b1564320407327178b85692397eb3a2b65. `rust.before.out` is a fresh public-API client observation at that revision, not reused T-2606 evidence. `native.out` uses unmodified installed ModSecurity v3.0.17 (Linux), pkg-config 3.0.17. Archive SHA-256: f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Rust 1.100.1 (20ddd0171 2026-11-25), Cargo 1.100.1; nightly rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11). Locked dependencies; inherited Cargo flags unchanged. No dependencies added/updated.

## Commands

From repository root:

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/ARGS-LITERAL-REPLAY-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/keyed-native
(cd verification/gaps/ARGS-LITERAL-REPLAY-001 && /tmp/keyed-native > native.out)
cargo run -p modsec --locked --example keyed_replay_evidence > verification/gaps/ARGS-LITERAL-REPLAY-001/rust.fixed.out
python3 verification/gaps/ARGS-LITERAL-REPLAY-001/compare.py
cargo test -p modsec --locked --test ordinary_macro_setvars literal_combined_replay::
```

`rules.template`, `targets.txt`, `cases.tsv`, the C++ client, and `crates/modsec/examples/keyed_replay_evidence.rs` preserve complete inputs and commands. Native log callback consumes default server log delivery; public retained RuleMessage data is emitted directly. A repeat after installing this callback produced byte-identical observations. No normalization of retained data; only the native version header is omitted by the comparator. Rust `Continue` is displayed as the native successful phase indicator `api=1,1`; the Rust client asserts the actual typed result. Both load successfully; native negative load terminates the client. Inputs are never sent to the network.

## Results and limits

40 pairs: 20 literal cases align after the fix, including 4 repaired combined-key cases. With `fruit=pear&fruit=peach`, native trace is `|peach|pear`; baseline Rust trace is `|pear|peach`. The same-rule singular context remains `ARGS:fruit=pear` on both. The adjacent assignment observes each candidate's updated trace; later TX readback agrees. Reversal, repeated equal values, interleaving, nonmatching occurrences, singleton, miss, empty and absent controls are retained.

The 20 pattern controls remain byte-identical before/after; 12 retain separate pre-existing discrepancies. Combined patterns select nothing in Rust (6 positive controls), while native selects both values in physical order. Query-only patterns have aligned TX effects but wrong singular name/value in Rust (6 positive controls). These are explicitly open, not claimed fixed or compatible. See ARGS-PATTERN-SELECTION-001 and ARGS-GET-PATTERN-CONTEXT-001.

Root cause: literal ARGS already enters ordinary per-candidate TX scheduling, but its contexts remain physical-forward, unlike source-specific keyed query traversal. The fix reverses only scheduling indices for positive standalone literal ARGS phase-1 query-only rules with no target updates. It does not mutate match occurrence storage, singular context, query provenance, references or captures. Native source rationale: `src/variables/variable.h` `VAR_WITH_DICT_ELEMENT` dispatches to keyed `AnchoredSetVariable::resolve`; `src/anchored_set_variable.cc` uses `equal_range`, unlike whole-collection/pattern iteration. No claim about arbitrary unordered-map layouts beyond these measured duplicate-key examples.

Bare ARGS (T-2606 / #1254), bare ARGS_GET identity (T-2608), chains, multiMatch, negation, updated targets, form/phase-2 behavior, unrelated operators and general compatibility are not changed or claimed. Existing form-pattern regressions remain required selected controls. Raw observations are development evidence; exact-head build/test/lint receipts are tracked separately in the PR. Gap closure awaits independent integrated confirmation.
