# T-1035 measured producer evidence

The tracked Rust UNIT replay executable was run from the workspace at
`cfec650d5a537b53976e67e5ba21840fa4ef3604` with the two ordinary synthetic
fruit operator inputs used by `unit_smoke.py`. Exact command, TSV input and
stdout are retained in `rust-observed.txt`. The executable invokes the public
`StringOperator::Contains` API. It observed true for “ripe pear” and false for
“ripe apple” against “pear”. These are raw measurements, not a paired report;
no source-bound serialized outcome rows or paired comparison are claimed here.
Availability gap: the native smoke producer currently emits its own rows but
not the discovery ledger needed to attest these observations through
`project_outcomes` and `paired_report`.
