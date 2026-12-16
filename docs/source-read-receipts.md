# Source read receipts

`Engine::load_file_with_receipt` opts in to an immutable `SourceRead` receipt for each successfully consumed file, in depth-first declaration order. Each receipt includes the requested path, canonical resolved path, canonical Include ancestry (outermost first), and exact UTF-8 bytes read. Duplicate includes remain distinct occurrences; empty files have empty byte vectors. Receipts are returned only when the complete ruleset loads successfully; errors remain errors and no partial ruleset/receipt is returned. Default loading retains no receipt byte copies. Capture reflects the bytes consumed during that load and is unaffected by later edits. This reports file source reads only—not external resource inventories, failed-load traces, or execution/coverage.

Use `load_file_with_config_and_receipt(path, &config)` when rules use registered extensions; the configured source counterpart is `load_sources_with_config_and_phrase_receipts(units, &config)`.

```rust
let (rules, reads) = modsec::Engine::new().load_file_with_receipt("rules.conf")?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

For one explicit in-memory root that includes local files, use `load_with_source_and_includes_with_receipt`; its configured counterpart accepts `EngineConfig`. The in-memory root is never opened or included in receipts; ancestry begins with actual containing disk files. Ordinary memory-root loading remains non-capturing.

For in-memory-root failures, receipt and ordinary loaders report the same typed error and physical source path/line when the source map identifies them. This is diagnostic context for the attempted load, not a partial receipt: failed loads return no receipt. Parser errors with ambiguous or unavailable origins may not have a physical span. See `verification/gaps/T1592-receipt-origin.md` for the preserved counterexample and tested API boundary.
