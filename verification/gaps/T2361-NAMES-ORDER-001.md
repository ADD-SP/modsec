# T2361-NAMES-ORDER-001 — interleaved repeated ordinary query-name selection

Status: **scoped implementation and permanent grouped regression committed; exact-checkpoint paired AFTER evidence pending from the participating Designer.** Related background: T2255-NAMES-PATTERN-001.

## Public observation and scope

The finding is from public PR #1088 comment #7805910359 (full discussion read through its final page). That comment reports ordinary `ARGS_GET_NAMES:/^m/` on `/orchard?melon=GUAVA&mango=PLUM&melon=PEACH`: native v3.0.17 retained `mango` as the selected candidate and in later TX state, while the measured Rust endpoint retained `melon`. Both sides reported count 3 and three candidate effects. The public report also states the reverse-order and operator-restricted controls, as well as mixed-case/reset controls. It supplies the exact triggering URI and representative complete rules; other details are faithfully reconstructed from those public fenced rules, and are not claimed to be historical original bytes. No historical private artifacts or inode continuity are claimed.

The production adjustment is restricted to slash-selected ordinary `ARGS_GET_NAMES` candidates and their retained selected-name metadata/effect sequence. It does not change bare names, literal selector multiplicity, ByMsg, `ARGS_GET` value projection metadata, chain/multiMatch behavior, operator regex matching, or bridge contracts. Existing #1088 `HaMpEr`, #1105 bare/literal, and related controls remain separate.

## Reproduction and tests

The permanent test is `interleaved_repeated_pattern_name_retains_native_selected_candidate` in the existing shared `request_count` test binary. It tests the public interleaving, reverse order, repeated same spelling, changed labels, case spellings, mixed repeats, altered payloads, fresh transactions, no-hit, and operator restriction. It asserts selected message values/names and later TX state, not only numeric counts. Reproduce with:

```sh
cargo test --locked -p modsec --test request_count interleaved_repeated_pattern_name_retains_native_selected_candidate
```

The current implementation orders selected result entries by the occurrence ordering from `collection_indices` on the original query-name occurrence map, retaining each selected entry's metadata; the last matching ordered candidate therefore supplies the observable matched context. Query-effect ordering uses the corresponding reverse order expected by the executor's effect application. No test-string recognition or fixed name ordering is present.

## Current endpoint and verification limits

Implementation endpoint: `43ecc2c637ce1361cf9e3e73b00853642f5f9073`. `cargo test --locked -p modsec --test request_count` passed (158 tests); `cargo build --locked -p modsec` passed; `cargo clippy --locked -p modsec --all-targets -- -D warnings` passed. `cargo +nightly fmt --all -- --check` did not pass due to formatting differences in pre-existing `crates/modsec/tests/grouped_sources/custom_count_operator.rs` and module ordering in `crates/modsec/tests/rule_origin.rs`; no unrelated formatting edits were made. This is author testing, not independent comparison. Exact-checkpoint AFTER pairing is pending and no new native measurement is claimed here.

No FFI or project-authored `unsafe` code was added or changed; no §6.4 object is identified as affected. This narrow record is not a claim of general compatibility or full closure. It excludes suites, scenarios, live traffic, instrumentation, interventions, real policies, and security testing.
