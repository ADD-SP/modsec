# RESOURCE key request-member macros

`initcol:resource=...` and `setrsc:...` now expand named `ARGS`, `ARGS_GET`,
`ARGS_POST`, and `REQUEST_COOKIES` members using dot or colon notation.
They use the current phase's request snapshot and the last selected value.
Missing members expand to empty, selecting the existing empty RESOURCE scope.
Expanded values are bytes, not another macro program. A non-UTF-8 final key
returns the existing structured collection-key error.

TX-dot and named request-header macros remain supported. Other macro families
are outside this bounded implementation; unsupported references remain errors.
Literal empty action arguments remain loader errors. This does not change
RESOURCE key activation order or assignment behavior within one action list.

See [paired evidence](verification/modsecurity-regression/evidence/T2884/REPORT.md).
