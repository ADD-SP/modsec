# Build and development

## Requirements

Install stable Rust with Edition 2024 support (Rust 1.85 or newer), plus nightly for formatting checks. The bootstrap has no third-party dependencies and commits `Cargo.lock`.

## Commands

Run from the repository root:

```sh
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

The current workspace contains only the empty `modsec-syntax` library, so these commands validate project scaffolding only. They do not constitute engine or compatibility verification. `verification/` and `tools/` are excluded and must be built/tested independently when added.
