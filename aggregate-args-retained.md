# Aggregate argument match text

For an ordinary single `ARGS` rule, retained `msg`, `logdata` and `tag`
`MATCHED_VAR` / `MATCHED_VAR_NAME` expansion uses the final successful
source-name group. Query, form and generated JSON leaves share this projection.
Repeated names are grouped case-insensitively at their first source occurrence;
a nonmatching occurrence can still establish a group's position.

This does not change captures, candidate evaluation or TX action replay. In
particular, interleaved duplicate-name TX scheduling remains a known difference.
Chains, `multiMatch`, target updates and unions are not covered by this repair.
See [evidence and limitations](verification/evidence/T2782-args-json/REPORT.md).
