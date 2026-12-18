# Ordinary query name-pattern source order (T-2699)

## Design and scope

`AnchoredSetVariable::resolveRegularExpression` in unmodified v3.0.17
`src/anchored_set_variable.cc` iterates the complete case-insensitive multimap,
filters names, and inserts selected values at the beginning of the result.
Operator filtering occurs afterwards. An unselected name or an early
nonmatching occurrence therefore still participates in dictionary layout.
Rust already models this selected GNU policy safely for bare ARGS_GET. Patterns
instead used arrival order and grouped only successful matches. Reuse the same
complete-source candidate projection before operator evaluation for ordinary
positive, standalone phase-one query patterns (ARGS_GET and query-only ARGS).
The existing occurrence queues associate names with ranks, never values;
capture snapshots follow the same physical occurrence. Appended selectors
retain their separate evaluation/declaration order. No hardcoded labels or IDs.

No claim for chains, multiMatch, form/body sources, cross-collection updates,
arbitrary C++ standard libraries, full audit/debug logs, regex highlights or
complete ModSecurity conformance. Only local inert plant/metal labels are used.

## Evidence lineage and baseline blocker

`T2698-report.md` and `before/` preserve the independent discovery report and
selected original observations from shared artifact
`ad94f4c0-e855-4f5f-a78f-0f8833b2cfd2`. That report's endpoint is fbd2c7de,
**not** the assigned post-#1297 baseline. Assigned HEAD was verified as
7dc9c0ff84512587f75bdb33c0c51e2429406956; preparation integrated main
235bfe7b8b110b4a720fd8807dfcdb67f0d372ce (#1299).
Both fail to compile: disabled multipart-inspection code in lib.rs matches
Ok/Err against MultipartParse (`baseline-build-failure.log`). T-2702 owns the
repair; no multipart production changes are included here.

Initial diagnosis used a temporary compile-only adapter of that unreachable-for-
these-GET-inputs multipart branch. It was removed from the candidate. The exact
patch and diagnostic build/test logs are retained in artifact
`1bf2706c-0f23-49ae-90b7-1685a16fd2c2`, not production code. Thus
`current-baseline-adapted/` is qualified diagnostic evidence, not an unmodified
exact-revision passing gate. It reproduces both new manifestations: 46/53
complete ordered projections equal, seven differences. The recorded T2689 fern
absent-literal shape now agrees (2/2), confirming #1297's existing repair; the
appended-pattern reed interleaving still differs in TX trace. No duplicate new
issue is filed for the already-fixed literal case.

Diagnostic candidate 3ea245405e41a38d6f87e724e2e5b93f545b2b52 plus temporary
adapter agrees on 53 matrix transactions, seven reductions and one minimal
T2689 check (61 paired transactions). Exact-head evidence below supersedes this qualified candidate result after
repaired main integration. `after/` stores raw native
and Rust results; source clients are retained. Native pkg-config/runtime report
3.0.17; Appendix A archive SHA-256 matches. No instrumentation; installed
/usr/local native implementation is unmodified. `provenance.txt` is the shared
reference provenance; current run rechecked archive hash and pkg-config version.

## Reproduction

From repository root, with installed native v3.0.17:

```sh
mkdir -p /tmp/t2699-client/src
cp verification/query-pattern-source-order/client.rs /tmp/t2699-client/src/main.rs
cp verification/query-pattern-source-order/client.Cargo.lock /tmp/t2699-client/Cargo.lock
printf '[package]\nname="t2698-independent"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$PWD" > /tmp/t2699-client/Cargo.toml
cargo build --manifest-path /tmp/t2699-client/Cargo.toml --locked --offline
c++ -std=c++17 -Wall -Wextra verification/query-pattern-source-order/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2699-native
python3 verification/query-pattern-source-order/compare.py /tmp/t2699-native /tmp/t2699-client/target/debug/t2698-independent /tmp/t2699-results
cargo test -p modsec --test ordinary_macro_setvars query_pattern_source_order --locked
```

Inherited Cargo configuration and flags remain unchanged. No cargo clean or
CARGO_TARGET_DIR override. `compare.py` retains raw rows, compares ordered load,
callback, retained phase/rule/message/data, TX reads and identity projections,
and separately compares the ordered metadata stream (the clients print that
stream in different placements). It asserts successful phase returns and no
native intervention. No value, identity, name, or message is rewritten. This
is directed verification, not random-validation credit. Permanent tests compare
all corresponding callback/retained/TX rows, phase results and owning identity;
no regex explanation equivalence is asserted.

## Checks (separate scopes)

- Build: baseline external-client `cargo build --manifest-path /tmp/t2698/Cargo.toml --locked --offline` FAILED, unrelated MultipartParse E0308; preserved log.
- Targeted tests: candidate plus temporary adapter, `cargo test -p modsec --test ordinary_macro_setvars query_pattern_source_order --locked`: PASS, exactly 3 tests.
- Scoped regressions: candidate plus adapter, `cargo test -p modsec --test ordinary_macro_setvars --test message_logging --test target_update --test request_fields --test phase1 --locked`: PASS, 789 tests (116/274/114/171/114). An initial invocation named nonexistent `arguments` target and ran zero tests; corrected above. No workspace run claimed.
### Final exact-source validation

Repaired main `3e669376db4b040c38b95ff487cce227ea5f2b3b` (#1304) was
merged into candidate `b9f02e485755443bbf44dc8e8a5a8f248f487fbc`.
No temporary adapter is present. Job `job-0000000000004751` used a fresh
checkout of that revision with inherited Cargo settings. Raw logs, native and
Rust observations and revision are archived as artifact
`91700f44-b621-4d6b-b611-9a88a0841a72` (T2699-exact-head-final-gates.tgz).

Each command below exited 0, independently recorded:
- Targeted: `cargo test -p modsec --test ordinary_macro_setvars query_pattern_source_order --locked`: 3 passed.
- Regression: `cargo test -p modsec --test ordinary_macro_setvars --test message_logging --test target_update --test request_fields --test phase1 --locked`: 789 passed.
- Library: `cargo test -p modsec --lib --locked`: 321 passed.
- Locked build: `cargo build --workspace --locked`: passed in the fresh job checkout (shared build cache retained; not an uncached build).
- Clippy: `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- Formatting: `cargo +nightly fmt --all -- --check`: passed.
- Native and standalone Rust builds and the reproduction command above:
  all 61 directed transactions agree (16 none, 16 literal, 16 pattern,
  3 recorded, 2 residual, 7 minimal, 1 minimal-T2689). Native pkg-config
  version 3.0.17 and Appendix A source archive hash rechecked.
No workspace test suite run or independent clearance is claimed. The final
documentation-only evidence commit does not change tested Rust sources.

## Project-owned unsafe/FFI inventory

No dependency, FFI declaration, unsafe block/function/impl or contract changes.
The sole production change permutes existing owned/borrowed candidate values
through the existing safe collection model. Source lifetime, buffer length,
allocation, error propagation and synchronous ownership remain unchanged.
Unlike replay-only fixes, candidate ordering can change the invocation sequence
of existing operators. Indirect project-owned FFI objects are
`crate::detector::detect_sqli`, `crate::detector::detect_xss`, and their declarations
`modsec_detect_sqli`, `modsec_detect_xss`; no other project-owned unsafe exists
in this revision. Native detectors receive the same independent live slices,
not retained pointers or new buffers. PCRE2 is reached through its external safe
Rust API, with owned range/subject snapshots preserved. This inventory is not an
independent §6.4 clearance; Driver was asked to arrange applicable dedicated
current-head coverage using ordinary inert inputs only.
