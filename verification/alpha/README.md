# Alpha seeded batch generator

This standalone Rust 2024 crate uses only the standard library. It emits deterministic JSON Lines records containing a `SecRule`, an intended-validity label, and two paired synthetic HTTP request inputs. The binary takes a decimal seed and case count:

```sh
cargo test --manifest-path verification/alpha/Cargo.toml
cargo run --quiet --manifest-path verification/alpha/Cargo.toml -- 42 10000 > cases.jsonl
```

Each record is one generator case; the two transaction fields are alternate synthetic inputs associated with that rule, not claims that either transaction matches. Seed and count reproduce the batch. Count is capped at one million. Approximately one case in seven is mutated: the current mutations remove a quote, substitute an unknown operator, or omit the action argument. `intended_valid` describes generator intent only and is not an oracle result.

## Covered subset and limitations

The small hand-authored grammar corpus varies six variable expressions, four operators, four transformations and three action combinations, then composes selections across those dimensions. It emits `SecRule` statements with a quoted operator expression and quoted action list, including phase, pass/deny, log/nolog, status, id, and message actions. The mutations supply negative syntax cases. Tests exercise determinism, seed sensitivity, combinations, paired request production, escaping, and batch boundaries.

This is deliberately **not** a complete implementation of the official ModSecurity v3.0.17 grammar and is not evidence of compatibility or accepted validity. In particular, it does not yet cover `SecAction`, chained rules, multiline/continued input, comments, quoting/escaping edge cases, collections and selectors, macro expansion, operators and transformations beyond the listed corpus, disruptive-flow controls, metadata/action ordering variations, directives/configuration, parser diagnostics, or grammar-derived depth/size boundaries. It does not invoke either the official reference implementation or a Rust engine, deduplicate cases, measure coverage, shrink failures, or meet any verification-round minimum by itself. It is an initial isolated bootstrap generator requiring independent review and substantial extension before formal use.

No network target is contacted; all generated traffic is synthetic and local data only. There are no external Rust dependencies. The library API is `generate(seed, count)`; the CLI serializes the same cases as JSONL for batch consumers.
