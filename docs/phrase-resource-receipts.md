# Phrase resource compilation receipts

`Engine::load_sources_with_phrase_receipts` is an opt-in variant of ordinary source loading. It returns `(RuleSet, Vec<PhraseResourceReceipt>)`; each successful `@pmFromFile`/`@pmf` file read contributes one receipt in compilation order. A receipt exposes the resolved path and the exact bytes used by compilation. Repeated references produce repeated receipts. Failed loads return the existing `SourceError`, and ordinary load APIs do not retain or return receipt data. `load_sources_with_config_and_phrase_receipts(units, &config)` provides the same receipts while compiling with registered extensions.

Relative resource paths are resolved against the corresponding rule source path. Receipts are snapshots of the successful read, not a promise that the file still has those bytes.
