# Synthetic position summary

This is a local, data-only comparison entry point for hand-authored synthetic positions. It reuses the established `project_pair` comparator and the report's pure summary assembler. A retained admission receipt proves linkage only; it does not prove producer dispatch or execution. Synthetic output is tagged `synthetic_data_only` and cannot be interpreted as official compatibility evidence.

Run `python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report` to reproduce equal, different and unavailable outcomes and measured-field totals. The KAT uses fruit labels only. Identity, stage, transaction and source-index bindings fail closed. Missing/invalid observations remain unavailable rather than false. This establishes no suite/stage credit and makes no compatibility claim.
