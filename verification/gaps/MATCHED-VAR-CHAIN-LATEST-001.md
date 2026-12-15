# MATCHED-VAR-CHAIN-LATEST-001: Chain latest singular match context

- Category: semantic difference
- Status: repaired in PR #400; independent reference controls and regression coverage recorded below; not independently verified.
- Scope: a successful chain updates singular `MATCHED_VAR` and `MATCHED_VAR_NAME` to that link's match. The existing earlier chain context and plural `MATCHED_VARS` behavior are retained. This record does not assert capture, scheduling, logging, or representation semantics.
- Discovery SHA: `b372456885ffd77e1473f92b8123af3d20fd3ff0`.
- Reference: unmodified installed ModSecurity v3.0.17 via public C++ API. Artifact `74849562-d13c-483a-a172-0a62645a7c39` contains exact source and observed output. Three-link synthetic ordinary header chain matched `apple` then `pear`; final `MATCHED_VAR @streq pear` caused status 470, while the `apple` discriminator did not. A `MATCHED_VAR_NAME` discriminator for the second header also caused status 470. The artifact documents environment, command, outputs, Rust counterpart, and limits.
- Rust regression: `matched_var_advances_to_each_successful_chain_link` covers pear after apple; `matched_var_name_target_uses_chain_match_name_and_resets` covers link name and reset. Added `matched_var_chain_order_and_missing_or_invalid_links` covers reversed apple/pear, absent later variable, and a typed numeric comparison against the ordinary string `pear`.
- Native evidence limits: reversed order, missing candidate, and typed-invalid controls were not run against native v3.0.17. They are Rust regressions only, not claimed as reference-confirmed behavior. No CRS behavior was tested.
- Reproduction: `cargo test --workspace --locked -p modsec matched_var_chain_order_and_missing_or_invalid_links`.
