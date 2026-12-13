# Seeded ModSecurity rule batch generator

This standalone Rust 2024 crate uses only `std` and is independent of the engine
under test. It generates seeded rule/request pairs for local compatibility
fixtures. It does not contact a server or run a ModSecurity implementation.

## Self-test and use

Run the substantive deterministic and output-shape tests with:

```sh
cargo test --manifest-path verification/beta/rule-generator/Cargo.toml
```

Build and generate 1,000 records from a reproducible seed, making every tenth
rule deliberately malformed:

```sh
cargo run --manifest-path verification/beta/rule-generator/Cargo.toml -- 12345 1000 10
```

The CLI writes case markers, rule text, and a synthetic local HTTP request to
stdout. Seed is an unsigned 64-bit integer; count is the batch size; the optional
third argument selects invalid-mutation cadence (zero disables mutations).
The library API (`Generator::new(seed).batch(count, invalid_every)`) also exposes
typed records for harnesses. The generator's xorshift PRNG is deterministic,
not cryptographic.

## Grammar and coverage limits

Valid records intentionally cover a starter subset of the ModSecurity v3.0.17
`SecRule` grammar: selected request variables, five operators, quoted literal
operands, selected transformations, a phase, and simple disruptive/logging
actions. Combinations are selected independently and paired with a synthetic
URI, headers, and body. Invalid records place an unknown action in the action
list. Its rejection and diagnostic have not been checked against the official
reference; malformed action-list syntax is not currently generated. This is a
bootstrap fixture generator only: it is
not a complete implementation of the official grammar and does not claim to
cover directives, chains, macro expansion, quoting/escaping edge cases, every
variable/operator/transformation/action, configuration state, or reference
implementation acceptance. Generated records must be checked against the
official reference before counting as valid verification cases. No compatibility
results or coverage percentages are asserted by this crate.
