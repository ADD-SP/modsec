# Fjord generator

Fjord is an independent, deterministic ModSecurity v3.0.17-inspired rule-case generator. It is a verifier tool only: it never links to an engine or sends network traffic. Its line protocol emits one compact v1 JSON case per line to stdout; diagnostics go to stderr.

## Build and use

```sh
cargo test --locked
cargo run --release -- --seed 42 --count 100 --mode mixed --offset 0 > cases.jsonl
cargo run --release -- --seed 42 --count 1000 --mode foundation > foundation.jsonl
```

Required flags: `--seed <u64>`, `--count <n>`, and `--mode grammar|combination|mutation|mixed|foundation`; optional `--offset <n>` selects a reproducible shard. Same generator version and arguments produce byte-identical records for each index. `mixed` round-robins the first three modes using the global offset.

Optional `--trace <path>` writes a separate JSONL provenance sidecar. It does not alter stdout cases or their IDs. Sidecar derivations describe the composer's witness tree; `null` means the emitted case was produced by another grammar rendering path, not that it has no provenance.

## Modes and limits

- `grammar`: emits source-traced official nested SecRule chains with head ID/phase/actions and a chain-legal child; child predicate varies hit/miss while the paired synthetic transaction remains part of the same case. Sidecar nodes identify source alternatives for head expression, chain action and child variable grammar. Unsupported/resource-dependent alternatives remain fail-closed. The public-loader self-test exercises unmodified v3.0.17; it is local evidence, not independent differential verification.
- `combination`: systematically walks variable, operator, transformation and action dimensions in a reproducible Cartesian cycle, including paired condition/action and chain cases.
- `mutation`: one unchanged control followed by 16 named categories (target value, invalid phase, unknown action, malformed ID, unknown variable/operator, quote/separator removal, directive arity/swap, line boundary, unterminated quote, empty phase, operator spelling, duplicate unknown action, and continuation) applied directly to recursive generated parents. Mutations do not use a malformed-fragment fallback; an edit that cannot apply leaves the parent unchanged, so inspect emitted category coverage rather than assuming every slot changes every parent. Every case, including rejection-oriented mutants, retains its paired synthetic transaction because a changed case can remain loadable. A control plus all 16 mutation categories repeats every 17 cases.
- `mixed`: deterministic interleaving of grammar, combination, and mutation.
- `foundation`: functional early-engine subset: condition match/nonmatch, TX writes and subsequent reads, action/deny/status, chained conditions, duplicate headers, body, response host input, plus an invalid-phase loader-rejection witness every ninth case. It does not claim broad grammar coverage.

All rule strings include their configuration (`SecRuleEngine On` and request/response body settings). Transactions are synthetic and local; no implicit Host header is added. Each case includes optional probe names. IDs are metadata, never a distinctness guarantee. `rules` is a UTF-8 JSON string; escaping preserves the exact rule bytes after JSON decoding.

## Version and coverage record

Generator version: 0.1.0. Schema: v1. Baseline syntax source: ModSecurity 3.0.17 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy` (inventory and Rust alternative catalog captured by `tools/grammar_inventory.py`; 15 nonterminals, 459 alternatives), and scanner `/opt/modsecurity-3.0.17/src/parser/seclang-scanner.ll` (383 named Flex definitions in this source snapshot). The inventory records SHA-256 for both inputs and the scanner's named definitions; it does not claim scanner-rule execution. Source-directed concrete renderers currently cover selected alternatives across directives/rules, variable and operator terminals, runtime strings, recursive target/action lists, setvar actions, and audit configuration; the complete inventory remains broader than executable rendering. Other generation modes add request/response/transaction/time/file/collection variables; string, regex, numeric and validation operator families; transformations; TX mutation, disruptive/non-disruptive actions; malformed action, id, phase, variable and operator mutations; request/response body, repeated headers, and paired TX probes. Combination mode advances its variable/operator/transformation/action axes systematically and assigns request-body, TX, and response targets compatible transaction phases. Parameters are seed, mode, count, offset. The inventory records production/alternative accounting, not proof that every alternative is reachable or correctly rendered.

**Coverage limits:** the inventory has 15 productions / 459 alternatives, broader than concrete renderability. This implementation adds actual source-traced chain composition, but does not claim exhaustive grammar alternatives, all directives, context-sensitive scanner coverage, or measured alternative coverage in accepted samples.

This is deterministic structured production-inspired generation and combinatorial sampling, not a parser generated from the complete `.yy` grammar. Only the separately invoked public-loader probe classifies v3.0.17 load results; it does not establish transaction behavior or engine compatibility. No generated count is a §5.5 effective differential count without reviewed tooling executing both engines and deduplicating cases.

## Dependency and quality evidence

The workspace intentionally has zero third-party dependencies; Cargo.lock contains only the local package. Thus no direct or transitive crates require pubtime checks, `cargo audit`, or `cargo deny` evaluation. Recheck after any dependency change. Commands: `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and (when installed) `cargo llvm-cov --locked --all-targets`.

## Offline reference-loader probe (author self-test only)

`reference/load_batch.cc` is a small verification-only driver using the installed public C++ API; it creates a fresh `RulesSet` for each NUL-delimited document. Build from this directory with:

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/load_batch.cc \
  $(pkg-config --cflags --libs modsecurity) -o reference/load_batch
cargo run --quiet -- --seed 42 --count 100 --mode grammar \
  | (cd reference && python3 check_generated.py)
```

The loader probe reports acceptance from the public `RulesSet::load` return code and does not execute transactions. Separately, the transaction smoke adapter does execute a limited fixed sequence, as described above; it is not a differential verifier. On this environment `pkg-config --modversion modsecurity` reports 3.0.17. The initial smoke run produced 100/100 loader accepts in grammar mode and 50 accepts / 50 rejects among 100 mutation cases at seed 42 (IDs preserve the raw records). This is only author-side syntax feedback, not formal §5.5 effective comparison counts; the Rust engine is unavailable here. Neither probe is claimed independently reviewed.

### Public reference batch transaction probe (author-side)

The focused host-effect check can be run separately from the loader probe:

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/transaction_smoke.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/fjord-tx-smoke
/tmp/fjord-tx-smoke
```

The persistent batch adapter accepts generated JSON documents but transports only SecLang, method, and URI; it creates a fresh `RulesSet` and `Transaction` per record and reports load result, public RuleMessage callback IDs, and intervention status. Generated headers, bodies, and probe names are omitted. It executes a fixed request-stage sequence, ignores transaction-processing return values, and does not report the advertised variable probes. The callback uses the unmodified public v3.0.17 API. `self_test.sh` asserts status classes, at least one accepted case with a reported match, accepted status 403, and an accepted matched non-blocking case; these do not prove generated chain hit/miss pairing. The separate hand-written TX-to-418 smoke is a narrow fixture. These author-side checks are not independent verification or evidence of Rust-engine compatibility. Historical coverage/test figures above are not asserted for the current revision. The grammar alternative inventory is complete as accounting, but production derivation remains a representative subset rather than exhaustive.

Run author-side reference checks with `bash reference/self_test.sh`; it builds the generator and transient C++ binaries, checks 64 grammar and combination cases per seed as loader-accepted, checks status-field ACCEPT and REJECT outcomes in foundation and mutation samples, then checks the separate TX-to-intervention fixture and a foundation batch's limited output assertions. These are narrow author-side probes and do not count as differential cases. It requires the installed local ModSecurity 3.0.17 and sends no network traffic.

## Public-loader self-test evidence

Run `reference/self_test.sh` to create a unique evidence directory under `${TMPDIR:-/tmp}`. Generator stdout is first captured as JSONL before checker invocation, so a checker failure preserves the exact input and cannot cause a generator broken pipe. The directory retains JSONL, TSV, and separate loader/transaction stderr logs. Concurrent invocations use independent directories and binaries.

Portable profile: `--profile portable` adds a seed-derived 64-bit token in a `REQUEST_URI @streq` condition and paired URI, producing deliberate hits/misses. The rule writes the token to `TX:fjord`; the only probe is `TX:fjord`. Marker rule ID 900000 is disjoint from generated IDs (930000–989999) and the generated initializer 929999; a test checks ranges and sampled generated rules. The reference self-test checks loader acceptance across three seeds and, for 96 emitted combination cases, checks the public v3.0.17 rule-log effect: marker observed iff URI hits, with both outcomes represented. Other generated rules may also log, so the assertion is specifically on the marker ID. This is a narrow synthetic fixture assertion, not full comparison of arbitrary generated rules' variable effects.

Dependency-age evidence: the committed lockfile contains only the local `fjord-generator` package and no third-party crates, so there are no direct or transitive crate versions whose crates.io publication age must be checked. `cargo audit` and `cargo deny check` complete successfully; `cargo llvm-cov --all-targets --summary-only` reports 93.24% line coverage overall (93.24% total; main 89.30%, grammar 97.40%).
