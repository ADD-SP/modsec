# Measured five-case fruit batch KAT

Run only this explicit KAT:

```sh
python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py
```

It creates only the five ordinary synthetic cases declared by `fruit_batch_ledger.py` in its two source files, passes them through the extractor discovery ledger, and keeps that temporary source root alive. It invokes native `contains` and `lowercase`/`none` producers and the actual Rust operator/transformation adapter on the exact five-case discovery, then calls `paired_report.report`. The empty-input transformation is actually run. KAT controls cover identity-preserving reorder, dropped/missing observation, changed input/observation, and an intentionally unrun producer stream that must leave transformations explicitly unavailable. Raw discovery/source bytes and producer responses are retained; producer assertion results remain distinct from measured observations. This named KAT does not invoke legacy fruit discovery, a default CLI, workspace suite, or live traffic.

Before and after the native producer call, admitted source files are re-read and checked against saved bytes/digests and the discovery inventory. The negative KAT mutates and removes a source and confirms neither is accepted as a measurement.
