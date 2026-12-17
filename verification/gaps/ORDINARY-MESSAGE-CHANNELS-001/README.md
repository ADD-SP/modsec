# Ordinary rule message channels (author evidence)

**Status:** implemented for the measured supported ordinary-rule scope; independent review/confirmation pending.

The author-trial directory preserves the exact participating Designer source bundle, patch, fixture files, raw ordered native and Rust observations, normalized comparisons, client source, commands, versions, and limitations. Its endpoint is the trial based on `d661a5a00d01600e3fe8cab843ebaa1071098ece`; it is not the production checkpoint. Native v3.0.17 was unmodified and observations used the documented public client API and shared physical fixture directory. See `DESIGN.md` and `reproduce-trial.sh` in that directory. Do not interpret the report as emitted-byte parity or independent verification.

The production regression is grouped in `crates/modsec/tests/repeated_logging.rs`; scope deliberately excludes chain and other nonordinary paths. The API preserves legacy `messages()` while adding `retained_messages()` and native-compatible channel visibility. Bilingual user documentation is `message-visibility.md`.
