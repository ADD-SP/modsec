# Synthetic position summary

This is a local, data-only comparison entry point for hand-authored synthetic positions. It reuses the established `project_pair` comparator and the report's pure summary assembler. A retained admission receipt proves linkage only; it does not prove producer dispatch or execution. Synthetic output is tagged `synthetic_data_only` and cannot be interpreted as official compatibility evidence.

Run `python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report` to reproduce equal, different and unavailable outcomes and measured-field totals. The KAT uses fruit labels only. Identity, stage, transaction and source-index bindings fail closed. Missing/invalid observations remain unavailable rather than false. This establishes no suite/stage credit and makes no compatibility claim.

The supplied declaration must repeat the receipt's source identity and provide
native/Rust bindings with exact ordinal, stage, transaction and stage-list
source index. Synthetic positions snapshot JSON-like field values on creation;
mutable caller containers cannot rewrite captured observations. A binding with
an explicit source index distinguishes legitimate repeated invocations carrying
the same stage/transaction labels; each selected row is compared at that exact
position. Without an index, repeated matching labels are ambiguous and fail
closed. Exact duplicate producer rows are competing claims to one occurrence
and fail closed even with an index. Missing side bindings and mismatched
position labels also fail closed.
This is positional data disambiguation, not proof that two positions represent
the same physical event. Reproduce with:

```sh
PYTHONPATH=verification/reference-regression python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report
```
