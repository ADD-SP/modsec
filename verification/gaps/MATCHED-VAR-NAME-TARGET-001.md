# MATCHED-VAR-NAME-TARGET-001: MATCHED_VAR_NAME target support

- Category: functional gap
- Status: implemented; independent v3.0.17 comparison remains outstanding.
- Scope: public singular `MATCHED_VAR_NAME` as a SecRule target, distinct from using `%{MATCHED_VAR_NAME}` as a macro. Existing `MATCHED_VAR` and `MATCHED_VARS` behavior is unchanged; no claims are made about plural name behavior.
- Discovery SHA: `91e844f6872ed01da8c6fff4e9b23eccc2000737`.
- Rust behavior: target compilation recognizes the singular selector; chain evaluation tests the matched candidate's name from its actual match context. Like other match context, it is local to a top-level rule and does not leak to later independent rules or fresh transactions.
- Regression: `persistent_collection_integration_tests::matched_var_name_target_uses_chain_match_name_and_resets` checks `ARGS:color` with `green`/`blue`, same-chain positive and negative cases, an independent next rule, and fresh transaction reuse. Existing macro handling (`MATCHED_VAR_NAME` expansion) is untouched.
- Limitation: no retained native v3.0.17 observation for `MATCHED_VAR_NAME` as a target is available at this point. Existing `MATCHED_VAR` observations establish chain-local behavior for that distinct selector only. Validate this singular-name target against the unmodified reference before closing the entry.
