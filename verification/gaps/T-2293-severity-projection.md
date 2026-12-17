# T-2293 — ordinary severity metadata projection

Status: regression coverage added; paired public-reference evidence is pending in the parallel comparison assignment. This is not a compatibility conclusion.

## Scope and reproducibility

The durable Rust regression is `crates/modsec/tests/compiled_metadata_native_fixtures.rs` (test `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` and test `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`). Run:

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

It exercises the eight canonical ordinary severity labels, case variants, numeric values 0–7, explicit rule override, inherited phase-default severity, selected public `RuleLabel` readback, and retained message severity from synthetic local pass/log rules. Invalid negative, floating, and nonnumeric severities are load errors in Rust. The tests do not establish native acceptance/rejection or equality of message ordering/data; those require the pending paired report.

No production lowering change is made: current Rust checks pass on the tested paths. No separate audit output or audit destination is exercised. The values are ordinary rule metadata, not a claim about host effects.
