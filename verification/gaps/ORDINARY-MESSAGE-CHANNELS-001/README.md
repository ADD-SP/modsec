# Ordinary rule message channels (author evidence)

**Status:** implemented for the measured supported ordinary-rule scope; independent review/confirmation pending.

The author-trial directory preserves the exact participating Designer source bundle, patch, fixture files, raw ordered native and Rust observations, normalized comparisons, client source, commands, versions, and limitations. Its endpoint is the trial based on `d661a5a00d01600e3fe8cab843ebaa1071098ece`; it is not the production checkpoint. Native v3.0.17 was unmodified and observations used the documented public client API and shared physical fixture directory. See `DESIGN.md` and `reproduce-trial.sh` in that directory. Do not interpret the report as emitted-byte parity or independent verification.

The production regression is grouped in `crates/modsec/tests/repeated_logging.rs`; scope deliberately excludes chain and other nonordinary paths. The API preserves legacy `messages()` while adding `retained_messages()` and native-compatible channel visibility. Bilingual user documentation is `message-visibility.md`.

## Escaped-quote logdata residual (T-2439)

A participating Designer reports a measured v3.0.17 public-callback mismatch on the escaped-quote fruit-label case: native `m_data` bytes are `706c756d205c2270656163685c22`, while Rust reports `706c756d205c2270656163685c` (the terminal quote byte is absent). The same report says plain/quoted controls agree and that missing, empty, `nolog`, and reuse controls were exercised. This is an author-side report, not independently reproduced evidence; its source-only evidence artifact was not accessible in this turn. Do not claim callback parity or close this residual. Exact reproduction commands, raw callback output and fixture must be attached before this observation is considered a reproducible gap record. The existing Rust API exposes structured retained messages and bytes; it does not expose a rendered host error-log line, and no log template is inferred here.
