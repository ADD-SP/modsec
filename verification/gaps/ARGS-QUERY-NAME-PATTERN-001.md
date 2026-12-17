# ARGS-QUERY-NAME-PATTERN-001

- **Category:** Compatibility behavior
- **Status:** Partially fixed; residuals remain open
- **Scope:** Slash-delimited member-name selectors on ordinary named `ARGS_GET` / `ARGS_POST` rules. This record does not cover count selectors or pattern-selected candidate traversal/order.
- **Discovery:** Public PR #1026 comment #7793216063, measured product base `2fc5c691b0d437336dee5658642154927083d941`.
- **Fix:** PR #1040, current author head `ccffdf2859906ee88de003624003fb383e313c7c`.

## Observation and bounded result

The public counterexample uses `ARGS_GET:/^basket_/` with `basket_02=MANGO&basket_11=PLUM`, a positive chain and a later TX/logdata read. On the base, the participating Designer's source-built paired run observed zero Rust chain events versus six native events over three transactions; the literal-key control agreed and corresponding misses emitted no events. The same measurement found a simple positive pattern rule failed to apply its named-query effect on Rust while native applied it. On the fix checkpoint, the Designer reports the public pattern chain and simple effect agree with native, alongside the literal and miss controls.

The Designer's finite paired report states 17/28 ordered streams agree before and 24/28 after. Three candidate-effect pattern variants and pattern-count selection still differ and are not fixed by this PR. Named exact-key neighboring #1023/#1033 controls were reported to agree. These are participating-author measurements, not independent verification. No general compatibility claim is made.

## Evidence and reproduction

Full source clients, shared fixture bytes/inputs, raw ordered observations, normalized projections, versions, commands and the Designer's report are retained under `verification/gaps/ARGS-QUERY-NAME-PATTERN-001/evidence/`. The source-only archive SHA-256 is `e422e4820becfaaf25f09b90f95f6235eee50aceb3ae765c650cf2cf042ac4c2`; its original-byte archive is preserved in the evidence package. Reports document fixture hashes and the limitation that before/after physical inode continuity was not preserved across the measurement. Public source of the originating rule/input is comment #7793216063 on PR #1026. These author measurements are not independent verification.

Permanent grouped regression: `crates/modsec/tests/chained_rules/query_candidate_effects.rs`, test `positive_pattern_selected_query_chain_updates_later_tx_state`. It covers positive pattern chain and later TX stage, simple setvar effect, same family, another name family, miss, and absent selector. Existing exact-key query candidate effects remain in the same shared test binary.
