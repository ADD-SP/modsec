# Compiled rule metadata

`RuleSet::rule_label` reads immutable declaration metadata from the finalized
compiled ruleset, before a transaction exists. Explicit severity and effective
severity are separate: `severity` records only a rule declaration,
`effective_severity` includes an inherited phase default, and
`severity_origin` distinguishes absent, explicit, and phase-default values.
Accuracy and maturity remain optional declarations; runtime message defaults
do not turn absence into a declared zero. Values are borrowed from the ruleset,
so evaluation adds no metadata copy. This Rust API shape is not a claim of
native API parity; observed retained record behavior is compared separately.

Regression/evidence: `cargo test -p modsec --test rule_origin --locked` and
`cargo test -p modsec --test rule_messages --locked`. The origin test exercises
the loader, finalized readback, retained records, two phases, late defaults and
two fresh transactions. Native v3.0.17 retained-record comparison and its exact
scope are recorded in `verification/gaps/COMPILED-RULE-METADATA-001.md`.
