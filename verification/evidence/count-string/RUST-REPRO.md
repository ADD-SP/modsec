# Bounded Rust public-API reproducer

From repository root, run `cargo test -p modsec --test request_count --locked`. The focused permanent test is `ordinary_string_operators_match_decimal_request_and_tx_counts` in `crates/modsec/tests/request_count.rs`; it loads actual SecRules through `Engine`, processes synthetic requests, and asserts retained `Outcome` values rather than parser acceptance alone.

The test covers the three operators, request/header and keyed TX count paths, zero/one/multiple synthetic fruit cases, negatives and missing controls, dynamic RHS, transforms, and decimal `2` versus `02`. See the adjacent README and `native-v3.0.17.tar.gz` for the separate 375-case original-v3.0.17 native measurement. These are author runs, not an independent two-engine comparison.
