# T-2293 — ordinary severity metadata projection

Status: a scoped lowering discrepancy was reported by the paired author probe and repaired; its source-based evidence package is pending. Independent review remains outstanding.

## Scope and reproducibility

The durable Rust regression is `crates/modsec/tests/compiled_metadata_native_fixtures.rs` (test `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` and test `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`). Run:

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

It exercises the eight canonical ordinary severity labels, case variants, numeric values 0–7, explicit rule override, inherited phase-default severity, selected public `RuleLabel` readback, and retained message severity from synthetic local pass/log rules. Invalid negative, floating, and nonnumeric severities are load errors for both SecRule and SecAction; numeric 8 remains accepted. The paired probe reported that the prior Rust SecRule/SecAction lowering accepted -1 while v3.0.17 rejected it; the common parser now rejects negative numeric severity in all three lowering paths. It also reported the omitted-severity public native readback as 0 versus Rust None; this distinct projection is not changed here and remains a residual to assess from the source-based report. Ordered messages and associated data are not asserted by this regression.

No production lowering change is made: current Rust checks pass on the tested paths. No separate audit output or audit destination is exercised. The values are ordinary rule metadata, not a claim about host effects.
