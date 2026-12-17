# T-2293 — ordinary severity metadata projection

Status: author-side public comparison reports the scoped lowering discrepancy repaired; independent review remains outstanding. Reproducibility bundle is checked in at `verification/evidence/T-2293/` (226 fixture files, SHA-256 manifest, public clients, replay/assertion scripts, versions and raw/normalized before/after results).

## Scope and reproducibility

The durable Rust regression is `crates/modsec/tests/compiled_metadata_native_fixtures.rs` (test `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` and test `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`). Run:

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

It exercises the eight canonical ordinary severity labels, case variants, numeric values 0–7, explicit rule override, inherited phase-default severity, selected public `RuleLabel` readback, and retained message severity from synthetic local pass/log rules. Invalid negative, floating, and nonnumeric severities are load errors for both SecRule and SecAction; numeric 8 remains accepted. The paired probe reported that the prior Rust SecRule/SecAction lowering accepted -1 while v3.0.17 rejected it; the common parser now rejects negative numeric severity in all three lowering paths. It also reported the omitted-severity public native readback as 0 versus Rust None; this distinct projection is not changed here and remains a residual to assess from the source-based report. Ordered messages and associated data are not asserted by this regression.

The production fix shares ordinary severity parsing across the three lowering paths and rejects negative numeric severity. No separate audit output or audit destination is exercised. The values are ordinary rule metadata, not a claim about host effects.


## Paired comparison (author evidence; not independent)

Agent-5424 reports comparison of 226 identical physical fixture files (per-input SHA-256 equality enforced) using both public clients against unmodified installed/runtime ModSecurity v3.0.17. The task fork was `34482c9ce239322e5d5be15df22922aa3a923cb2`; BEFORE ran on that source and AFTER on `ff10853561a55c7d198bbbd4e310576c8c10c710`. The original source archive SHA-256 was `1629daa0314543d0d01be3c20623df0c230f50b15c28b3d2d30aedd48a99f609`; its contents are now checked in. Manifest verification succeeded for all 226 fixture files. Replay of preserved records: `assert.py` reports BEFORE 450/452 (the two failures are explicit -1 Rust loads), `assert-after.py` reports AFTER 452/452, and `compare.py` confirms unchanged inputs and only two Rust outputs changed. This verifies preserved outputs and assertions, not a fresh execution of the two clients. After-fix load comparisons have no differences. Exact messages still differ for 54 omitted-severity representations; mapping Rust `None` to native 0 is an explicitly separate projection, not exact equality.

To replay from this directory, follow `verification/evidence/T-2293/README.md`; the clients and scripts are source-only. The native client compiles against the local unmodified ModSecurity via pkg-config. Recorded runtime/build versions and raw public outputs are retained in the bundle. Assertions independently check ordered messages, context, associated data, phase, severity, transaction results and fresh GET/POST/GET behavior. Native returns and Rust `Continue` are separately observed; no claim is made about host log delivery, audit serialization, or internal ordering equivalence. This author evidence does not replace independent review.
