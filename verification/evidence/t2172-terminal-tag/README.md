# Terminal tag physical suffix evidence

This is participating-designer evidence, not independent verification. It compares
identical preserved physical rule inputs with installed unmodified ModSecurity
v3.0.17 and Rust. Raw ordered records, normalization, clients, commands, versions,
source hashes, and before/after reports are retained alongside the input files.
See `REPORT.md` for scope and limitations. The Rust AFTER run used the scratch
implementation at the base SHA, not this PR head. Native AFTER data reuses the
original native run; it was not remeasured.

Reproduce the Rust fix from the base revision with `physical-cr.patch` and the
commands documented in `REPORT.md`. Only isolated synthetic ASCII fruit-label
pass/log rules were used. No production libmodsecurity linkage, unsafe changes,
security scenarios, live traffic, or broad startup/suite runs are involved.
