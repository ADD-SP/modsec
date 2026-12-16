# Synthetic position summary KAT correction

The synthetic wrapper now validates each supplied nonnegative `source_index` against its explicit side binding, but does not treat it as a Python list offset. It selects exactly one stage by declared `(stage, transaction)` identity, then delegates to `stage_projection.project_pair` using the projector's unique-identity mode. Ambiguous/duplicate and absent stages, mismatched bindings, and malformed records remain unavailable/rejected; no order-based inference is made. Assertions remain separate from measured actual fields.

Reproduce using only hand-authored inert values (no fixture, corpus, producer, engine, or process):

```sh
cd verification/reference-regression
python3 -m unittest test_synthetic_aggregation.py test_stage_projection.py
```

The KAT exercises `fruit/apple`, synthetic status labels `apple`/`banana`, distinct explicit source indices (0 and 1), an unrelated extra stage, the real wrapper → projector → summary path, equal and different measurements, identity/binding/source-index controls, and assertion/actual separation. It is data-only and makes no compatibility or execution claim. Result on implementation checkout: 8 wrapper tests and existing projector suite pass.
