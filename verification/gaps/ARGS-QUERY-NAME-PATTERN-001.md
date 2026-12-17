# ARGS-QUERY-NAME-PATTERN-001

- **Category:** Compatibility behavior
- **Status:** Partially fixed; residuals remain open
- **Scope:** Slash-delimited member-name selectors on ordinary named `ARGS_GET` / `ARGS_POST` rules. This record does not cover count selectors or pattern-selected candidate traversal/order.
- **Discovery:** Public PR #1026 comment #7793216063, measured product base `2fc5c691b0d437336dee5658642154927083d941`.
- **Fix:** PR #1040 production change at `80d0f8622fdb2d78227f2e807cc5ccb459e0c41a`, retained on current exact author head `b2d7f4a5e1b907d11f60a385660146e8e33de231` (which adds fresh evidence only).

## Observation and bounded result

The public counterexample uses `ARGS_GET:/^basket_/` with `basket_02=MANGO&basket_11=PLUM`, a positive chain and a later TX/logdata read. On the base, the participating Designer's source-built paired run observed zero Rust chain events versus six native events over three transactions; the literal-key control agreed and corresponding misses emitted no events. The same measurement found a simple positive pattern rule failed to apply its named-query effect on Rust while native applied it. On the fix checkpoint, the Designer reports the public pattern chain and simple effect agree with native, alongside the literal and miss controls.

The first paired report measured an earlier production checkpoint and must not be represented as a `b2d7` run. To resolve that provenance mismatch, the participating Designer freshly rebuilt and reran both baseline `2fc5c691b0d437336dee5658642154927083d941` and requested production head `b2d7f4a5e1b907d11f60a385660146e8e33de231` from source this turn, on the same restored physical fixture and input files. The fresh run again observed 17/28 ordered streams before and 24/28 after; the public chain is 0/6→6/6 and simple pattern effect 0/9→9/9, with literal/miss controls unchanged. Three candidate-effect pattern variants and pattern-count selection still differ and are not fixed by this PR. Named exact-key neighboring #1023/#1033 controls continue to match. These are participating-author measurements, not independent verification. No general compatibility claim is made.

## Evidence and reproduction

Full source clients, shared fixture bytes/inputs, raw ordered observations, normalized projections, versions, commands and the fresh Designer report are retained under `verification/gaps/ARGS-QUERY-NAME-PATTERN-001/evidence/fresh-b2d7/`. Source archive SHA-256: `c011f389f3427faa09ee94d7d39b4843c498a2369b0b9836e4d79004df232200`; extracted fresh report SHA-256: `fe060837078ede72d4d6e2758d51c9d529ec94e928ce734ada3007087f0595cb`. Its `PAIRED-REPORT.md` supersedes pending-AFTER statements in earlier reports and clearly distinguishes historical endpoints. It records fixture hashes and same-run physical identities; no historical cross-turn inode continuity is claimed. Public source of the originating rule/input is comment #7793216063 on PR #1026, retained as `public-7793216063.md`. These author measurements are not independent verification. Product test, Clippy, formatting and production warnings-as-errors outcomes remain the separately recorded author checks, not part of the Designer's measurement.

Permanent grouped regression: `crates/modsec/tests/chained_rules/query_candidate_effects.rs`, test `positive_pattern_selected_query_chain_updates_later_tx_state`. It covers positive pattern chain and later TX stage, simple setvar effect, same family, another name family, miss, and absent selector. Existing exact-key query candidate effects remain in the same shared test binary.
