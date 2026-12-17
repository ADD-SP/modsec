# T-2293 — ordinary severity metadata projection

Status: author-side public comparison reports the scoped lowering discrepancy repaired; independent review remains outstanding. Full comparison archive is recorded below but currently unavailable in this checkout.

## Scope and reproducibility

The durable Rust regression is `crates/modsec/tests/compiled_metadata_native_fixtures.rs` (test `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` and test `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`). Run:

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

It exercises the eight canonical ordinary severity labels, case variants, numeric values 0–7, explicit rule override, inherited phase-default severity, selected public `RuleLabel` readback, and retained message severity from synthetic local pass/log rules. Invalid negative, floating, and nonnumeric severities are load errors for both SecRule and SecAction; numeric 8 remains accepted. The paired probe reported that the prior Rust SecRule/SecAction lowering accepted -1 while v3.0.17 rejected it; the common parser now rejects negative numeric severity in all three lowering paths. It also reported the omitted-severity public native readback as 0 versus Rust None; this distinct projection is not changed here and remains a residual to assess from the source-based report. Ordered messages and associated data are not asserted by this regression.

No production lowering change is made: current Rust checks pass on the tested paths. No separate audit output or audit destination is exercised. The values are ordinary rule metadata, not a claim about host effects.


## Paired comparison (author evidence; not independent)

Agent-5424 reports comparison of 226 identical physical fixture files (per-input SHA-256 equality enforced) using both public clients against unmodified installed/runtime ModSecurity v3.0.17. The task fork was `34482c9ce239322e5d5be15df22922aa3a923cb2`; BEFORE ran on that source and AFTER on `ff10853561a55c7d198bbbd4e310576c8c10c710`. The combined source-only evidence archive is `4dd8c2e3-6c37-45fd-a3c1-df433a6f8a3d`, SHA-256 `f2ee6434477b5847eea98b260a7d61b184df51afc4847ed24f82338c0ac49e34`, 80,911 bytes. Contents reported: native/Rust clients, fixtures, raw and normalized BEFORE/AFTER results, assertions, build logs and scripts. It was not retrievable by this author (`download_artifact` returned unavailable), so the fixture bytes and full actual-output files are not checked into this PR; this is an explicit evidence packaging limitation.

Reported reproduction from the archive: copy `rust.rs` to `crates/modsec/examples/t2293_observe.rs`; `cargo build --locked -p modsec --example t2293_observe`; compile `native.cpp` with `c++ native.cpp $(pkg-config --cflags --libs modsecurity)`; run `run.py <rust-client> before` and the corresponding `after` invocation; run `assert.py`, `assert-after.py`, and `compare.py`. Reported independent literal assertions: 452 checks; BEFORE 450 pass / 2 fail, AFTER 452 pass. The two BEFORE failures were explicit negative severity (`-1`) accepted by Rust for SecRule and SecAction but rejected by native; AFTER both reject. Numeric 8 is accepted by both. The 54 omitted-severity comparisons remain distinguished: native public readback is numeric 0 while Rust is `None`, not asserted equal. Reported other cases matched for labels/case aliases, numeric 0–7, inherited phase 1/2 defaults, explicit override, nonmatches, fresh GET/POST/GET observations, and empty `RULE.severity` macro logdata. Native returns and Rust `Continue` were separately observed; no claim is made about host log delivery, audit serialization, or internal ordering equivalence. This author evidence does not replace independent review.
