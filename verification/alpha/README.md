# Alpha seeded batch generator

This standalone Rust 2024 crate uses only the standard library at runtime. It emits deterministic JSON Lines records containing a `SecRule`, the exact mutation operation (or `null`), and two paired synthetic HTTP request inputs. The binary takes a decimal seed and case count. The test suite additionally requires Python 3 (`python3`) to independently parse a JSONL record; install Python 3 and ensure `python3` is on `PATH` before running `cargo test`. Generation itself does not require Python. Run the test and generator commands from the repository root:

```sh
cargo test --manifest-path verification/alpha/Cargo.toml
cargo run --quiet --manifest-path verification/alpha/Cargo.toml -- 42 10000 > cases.jsonl
```

Each record is one generator case; the two transaction fields are alternate synthetic inputs associated with that rule, not claims that either transaction matches. The POST fixture includes a form content type and a body whose byte length matches its `Content-Length`. Seed and count reproduce the batch. Count is capped at one million. One case in seven has its first double quote deleted and records `delete_first_double_quote`; other cases record `null`. This records a mutation, **not a syntax-validity classification**. Neither candidate validity nor invalidity has been checked against the v3.0.17 reference parser/compiler.

## Covered subset and limitations

The small hand-authored grammar corpus varies six variable expressions, four operators, four transformations and three action combinations, then composes selections across those dimensions. It emits `SecRule` statements with a quoted operator expression and quoted action list, including phase, pass/deny, log/nolog, status, id, and message actions. The sole mutation deletes the first double quote. It is not asserted to be a syntax error: parser recovery and grammar interpretation require reference confirmation. No claim is made that unknown operators are syntax errors; operator resolution is a later semantic/compiler concern. Omitting actions is also not treated as malformed, since actions can be optional. Tests exercise determinism, seed sensitivity, combinations, paired request production (including content type and content length/body consistency), mutation metadata, escaping, and batch boundaries.

This is deliberately **not** a complete implementation of the official ModSecurity v3.0.17 grammar and is not evidence of compatibility or accepted validity. In particular, it does not yet cover `SecAction`, chained rules, multiline/continued input, comments, quoting/escaping edge cases, collections and selectors, macro expansion, operators and transformations beyond the listed corpus, disruptive-flow controls, metadata/action ordering variations, directives/configuration, parser diagnostics, or grammar-derived depth/size boundaries. It does not invoke either the official reference implementation or a Rust engine, deduplicate cases, measure coverage, shrink failures, or meet any verification-round minimum by itself. It is an initial isolated bootstrap generator requiring independent review and substantial extension before formal use.

No network target is contacted; all generated traffic is synthetic and local data only. There are no external Rust dependencies. The library API is `generate(seed, count)`; the CLI serializes the same cases as JSONL for batch consumers.
