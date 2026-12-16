# T-1606 paired evidence (author-side)

## Scope and method

This is a benign local paired check of the existing synthetic fixture, not a replay of unavailable #827 raw inputs. The physical inputs are `native/rules.conf`, `native/cases.tsv`, `native/minimal.conf`, and `native/minimal.tsv`; `native/native.cpp` is the unmodified public C++ API client. Rust's source-level regression is `unkeyed_name_candidate_effects_replay_every_request_and_response_match` in `crates/modsec/tests/header_name_selectors.rs`. It intentionally uses fruit labels and header values different from those labels. No network, instrumentation, external traffic, or production changes to direct retention, keyed selection, or chains are involved.

## Results

Environment: installed `pkg-config modsecurity` reports 3.0.17. Native command: `cd verification/t1523-unkeyed-names/native && ./reproduce.sh`; exit 0, checker says `PASS: ten measured native cases; msg/data identical; direct none/lowercase and later TX assertions; empty headers`. Native output contains direct and later `msg`/`data` for request and response, including lowercase transformation; the checker verifies values and order. This establishes the existing native public-API behavior for that fixture.

Rust regression command: `cargo test -p modsec --test header_name_selectors unkeyed_name_candidate_effects_replay_every_request_and_response_match -- --exact`; exit 0, 1 passed, 7 filtered. The committed assertions separately observe direct matched-name context and later TX trace/value for A,B,A and reverse order, in both request and response phases. Previous implementation source at parent `9ff2af01407f76338987a72ee2164aadb55d1713` excludes both NAMES families from the per-candidate replay-family list; this change adds them to that existing path. That is source-level before/after evidence, not a captured execution of the parent on the exact new test.

The preserved T-1523 fixture also checks direct msg/data retention. The candidate replay change does not alter interpolation/log retention code: native direct `msg`/`data` passes, and Rust's existing `unkeyed_header_name_match_context_keeps_selected_spelling_and_tx_snapshot` regression asserts the direct retained request/response context. The new TX trace test is distinct and exercises the repaired per-candidate effects. No claim is made that a same-source exact fixture was run against both revisions; the Rust regression currently constructs its rule inline rather than reading the native `.conf`/TSV.

## Limits and unsafe disposition

This is targeted evidence, not exhaustive v3.0.17 compatibility proof. The only production file changed is safe Rust `crates/modsec/src/evaluate.rs`; the test changes are Rust. The path touches ordinary candidate evaluation and the existing TX-write replay helper; it does **not** call or modify `header_index_order.cpp` / `modsec_header_indices`, and introduces no unsafe block, unsafe function, or unsafe impl. No §6.4 object is affected by this diff. Direct host readback, keyed targets, chain execution, and whole-header-value selectors remain outside this increment.
