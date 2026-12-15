# Measured five-case fruit batch KAT

Run only this explicit KAT:

```sh
python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py
```

It creates only the five ordinary synthetic cases declared by `fruit_batch_ledger.py`, passes them through the extractor discovery ledger, keeps its temporary source root alive during both producer invocations, runs the real native `contains`/`lowercase`/`none` implementation and the real Rust component adapter, then calls `paired_report.report` on that exact discovery. The KAT includes identity-preserving reorder, dropped/missing observation and changed-observation controls. Raw discovery/source bytes, native raw responses and Rust response bytes are retained; expected-value assertions remain separate from cross-component observable equality. This named KAT does not invoke the legacy fixture discovery command, default CLI, workspace suite, or live traffic.

Before and after both producer calls, admitted source files are re-read and checked against saved bytes/digests and the discovery inventory. The negative KAT mutates and removes a source and confirms neither is accepted as a measurement.
