# T-1012: literal tag target additions

- Category/status: feature subset / implemented; independent review and upstream comparison pending.
- Scope: one positive literal argument selector (`ARGS`, `ARGS_GET`, `ARGS_POST`) added to each exactly tagged rule.
- Evidence SHA: pending final PR head.
- Synthetic input: `crates/modsec/tests/target_update.rs`, tests `tag_target_update_adds_literal_argument_to_matching_rule_only`, `tag_target_updates_match_exact_tag_and_preserve_appended_candidate_order`, and `tag_target_update_rejects_bad_targets_and_unsupported_matched_rules`.
- Reproduction: `cargo test -p modsec --test target_update --locked`.
- Expected/observed: existing plus added targets cause the tagged rule to match the fruit argument; unrelated labels remain unchanged; invalid/unsupported forms produce load errors. Exact case/prefix and directive ordering controls are asserted.
- Upstream basis: unmodified `/opt/modsecurity-3.0.17/src/rule_with_operator.cc` applies target exceptions when `containsTag` matches; `src/rules_exceptions.cc` stores tag update directives. A direct end-to-end native transaction comparison is still pending and is not claimed here.
- Limitations: only the specified positive argument-selector subset; no removals, exclusions, regexes, or broader variable families.
