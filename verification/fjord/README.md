# Fjord generator

Fjord is an independent, deterministic ModSecurity v3.0.17-inspired rule-case generator. It is a verifier tool only: it never links to an engine or sends network traffic. Its line protocol emits one compact v1 JSON case per line to stdout; diagnostics go to stderr.

## Build and use

```sh
cargo test --locked
cargo run --release -- --seed 42 --count 100 --mode mixed --offset 0 > cases.jsonl
cargo run --release -- --seed 42 --count 1000 --mode foundation > foundation.jsonl
```

Required flags: `--seed <u64>`, `--count <n>`, and `--mode grammar|combination|mutation|mixed|foundation`; optional `--offset <n>` selects a reproducible shard. Same generator version and arguments produce byte-identical records for each index. `mixed` round-robins the first three modes using the global offset.

## Modes and limits

- `grammar`: structured SecRule, SecAction, chains, variable lists, transformations, phases and actions; generated forms are intended as grammar-valid candidates, not asserted valid by this generator.
- `combination`: seeded combinations of variables, operators, transformations, and actions, including paired condition/action and chain cases.
- `mutation`: deliberate lexical, directive, operator, action, phase, quote and truncation mutations. Rejection-oriented cases use no transaction; valid-looking controls include one.
- `mixed`: deterministic interleaving of grammar, combination, and mutation.
- `foundation`: functional early-engine subset: condition match/nonmatch, TX writes and subsequent reads, action/deny/status, chained conditions, duplicate headers, body, response host input. It does not claim broad grammar coverage.

All rule strings include their configuration (`SecRuleEngine On` and request/response body settings). Transactions are synthetic and local; no implicit Host header is added. Each case includes optional probe names. IDs are metadata, never a distinctness guarantee. `rules` is a UTF-8 JSON string; escaping preserves the exact rule bytes after JSON decoding.

## Version and coverage record

Generator version: 0.1.0. Schema: v1. Baseline syntax source: `/opt/modsecurity-3.0.17/src/parser` and official SecLang source tree, ModSecurity 3.0.17. Parameters are seed, mode, count, offset; coverage dimensions include directive shape, variables, operator family, phase, chains, transformations, action families, malformed quotes/tokens/actions/phases, request methods/URI, repeated headers, request/response body, TX probes. This is randomized structured sampling, not an exhaustive grammar enumerator. Runtime validity and behavior must be checked by the separately managed differential harness.

## Dependency and quality evidence

The workspace intentionally has zero third-party dependencies; Cargo.lock contains only the local package. Thus no direct or transitive crates require pubtime checks, `cargo audit`, or `cargo deny` evaluation. Recheck after any dependency change. Commands: `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and (when installed) `cargo llvm-cov --locked --all-targets`.
