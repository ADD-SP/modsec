# Parser observation CLI

This offline batch tool exports raw observations only; it performs no comparison, normalization, shrinking, or reference instrumentation. It consumes one case per physical input line (LF delimiter) and emits one JSON envelope per case. Empty stdin is an empty batch. A final LF creates a final empty case. Modes are `lex`, `parser`, and `ast` (`parser` is the parser-result view). Source bytes are hex encoded so arbitrary bytes and diagnostics are preserved without UTF-8 decoding.

The dependency is intentionally an external checkout: `/opt/tasks/T-014/crates/modsec-syntax`, pinned to source revision `e8693d494c5632630346086f8bebb86ee37e1a9b`. Verify provenance with `git -C /opt/tasks/T-014 rev-parse HEAD` before building. Do not replace this with another parser implementation.

Build/run: `cargo run --manifest-path verification/parser-observer/Cargo.toml -- lex < cases.bin`. Run tests with `cargo test --manifest-path verification/parser-observer/Cargo.toml`.
