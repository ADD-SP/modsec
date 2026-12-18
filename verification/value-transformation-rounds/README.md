# Value multiMatch rounds (T-2917)

The generic selector evaluator no longer repeats operators, actions and logs
for unapplied transformations. Independent equal-valued physical arguments and
returns to earlier values remain separate rounds. Byte deduplication is not the
rule: length/nonempty parity report application even with equal output;
cmdLine/compressWhitespace report only length changes, but their output still
feeds subsequent transforms. Custom transforms retain their existing successful
call contract; errors propagate.

The local pristine v3.0.17/Rust public-API comparison actually executed 156 fixed
synthetic pairs: 102 equal before, 151 after, including the original reduction.
Five existing selected ARGS query/body visitation-order residuals remain in
`residuals/`, not marked compatible. `cases.tsv` explicitly lists the 151 matching
permanent snapshots; the runner still executes and reports all 156 pairs.
Coverage includes query/form, duplicates, case, empty/missing, captures, TX
increments, callbacks/retained logs, five phases and fresh-transaction isolation.
The comparator also has known-answer/fault controls.

```
CARGO_NET_OFFLINE=true cargo test -p modsec --lib multimatch_ --locked
CARGO_NET_OFFLINE=true cargo test -p modsec --test request_fields value_transformation_rounds --locked
python3 -m unittest discover -s verification/value-transformation-rounds -p 'test_*.py'
OUT=/tmp/t2917-new WORK=/tmp/t2917-clients bash verification/value-transformation-rounds/reproduce.sh
```

OUT must not exist. No traffic, oracle modifications or instrumentation; inherited
Cargo settings and locked offline dependencies. No new dependencies, public API
or unsafe. Indirect detector/geo objects still require independent §6.4 evidence.
The Gap remains OPEN pending independent review and merged-main verification.

This is not a full compatibility, random-count, coverage or acceptance claim;
§2.2 is not met. Specialized scalar/TX/count paths, selected source order, bare
ARGS_GET phase-2 labels and full official/CRS suites are excluded. See REPORT.md
for design, versions, hashes, commands and separately scoped checks. Raw paired
archive: `162112b0-1c50-43c8-a3a7-628eeb9258e4`.
