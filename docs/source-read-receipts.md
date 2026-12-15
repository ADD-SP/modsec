# Source read receipts

`Engine::load_file_with_receipt` opts in to an immutable `SourceRead` receipt for each successfully consumed file, in depth-first declaration order. Each receipt includes the requested path, canonical resolved path, canonical Include ancestry (outermost first), and exact UTF-8 bytes read. Duplicate includes remain distinct occurrences; empty files have empty byte vectors. Receipts are returned only when the complete ruleset loads successfully; errors remain errors and no partial ruleset/receipt is returned. Default loading retains no receipt byte copies. Capture reflects the bytes consumed during that load and is unaffected by later edits. This reports file source reads only—not external resource inventories, failed-load traces, or execution/coverage.

```rust
let (rules, reads) = modsec::Engine::new().load_file_with_receipt("rules.conf")?;
# Ok::<(), Box<dyn std::error::Error>>(())
```
