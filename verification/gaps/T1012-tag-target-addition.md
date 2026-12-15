# T-1012: literal tag target additions

- Category/status: feature subset / implemented; independent review and upstream comparison in progress.
- Scope: one positive literal argument selector (`ARGS`, `ARGS_GET`, `ARGS_POST`) added to each exactly tagged rule.
- Evidence SHA: `6ff544ebbe683022190081f182d26d42f506929f` (test assertions); raw reference results are preserved under `verification/gaps/evidence/T1012-native/`.
- Synthetic input: `crates/modsec/tests/target_update.rs`, tests `tag_target_update_adds_literal_argument_to_matching_rule_only`, `tag_target_updates_match_exact_tag_and_preserve_appended_candidate_order`, and `tag_target_update_rejects_bad_targets_and_unsupported_matched_rules`.
- Reproduction: `cargo test -p modsec --test target_update --locked`.
- Expected/observed: existing plus added targets cause the tagged rule to match the fruit argument; unrelated labels remain unchanged; invalid/unsupported forms produce load errors. Exact case/prefix and directive ordering controls are asserted.
- Upstream basis: unmodified `/opt/modsecurity-3.0.17/src/rule_with_operator.cc` applies target exceptions when `containsTag` matches; `src/rules_exceptions.cc` stores tag update directives. The full measured public outcomes are preserved per fixture in `verification/gaps/evidence/T1012-native/out/*.retained` (16 fixtures, including ordered labels/data, load results, URIs, phase results and counts); raw stdout/stderr are in `out/*.txt`. `run.sh` replays and byte-compares every retained observation, then runs a mutation KAT proving a deliberately changed synthetic expected label fails the checker. On this checkout, `./run.sh` passed: all 16 retained observations matched and the mutation KAT rejected the altered expectation. This does not substitute for independent Rust verification.
- Limitations: only the specified positive argument-selector subset; no removals, exclusions, regexes, or broader variable families.
