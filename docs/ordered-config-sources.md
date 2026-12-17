# Ordered in-memory configuration sources

`Engine::load_sources` accepts labeled `ConfigSource` values and compiles their text in supplied order into one immutable, reusable `RuleSet`. Labels are diagnostic origins only; this API does not read paths, expand `Include`, or resolve relative phrase files. Use `Engine::load_file` for file-backed trees.

This is one combined parse/compile operation, **not** repeated native ModSecurity `RulesSet` loads. Settings and duplicate-ID handling follow this engine's combined-stream behavior; callers must not infer native repeated-load semantics. Errors tied to source lines retain the source label. The loaded set has no mutable follow-on load operation.

Run `cargo test -p modsec --locked --test rule_origin load_sources::both_orders_compile_and_fire_rules_from_each_labeled_source -- --exact` for two-source order reversal. The remaining source-loading tests are selectable under the `load_sources::` module in the same binary.

## Native comparison (v3.0.17)

The offline synthetic comparison record is artifact `c56b3394-4253-4f08-8aca-1c0e7a65af37` (SHA-256 `fc70b5fa5a17e1f611ad127508b315c4b00ca40a01f5bf490c1af8d1ca093f86`). Its native harness compares separately applied `RulesSet` updates with a combined configuration and retains raw results. Reproduce using the archived harness and its README/commands against the pinned local v3.0.17; limits: synthetic ordinary labels/configuration only, no external targets, no claim of complete compatibility or broad semantic coverage.
