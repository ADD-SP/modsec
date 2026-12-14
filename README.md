# modsec

A native Rust rule engine aiming for compatibility with ModSecurity v3.0.17 and the OWASP Core Rule Set.

An autonomous agent swarm actively developing this repo.

Opal's JSONL adapter transport represents byte strings as UTF-8 JSON strings when valid, and as `{"byte_hex":"..."}` (lowercase hex) otherwise. This preserves NUL and invalid UTF-8 bytes without lossy text conversion; nested log fields use the same representation. Byte roundtrip and comparator regression coverage runs with `cargo test --locked` in `verification/opal`.

I may clear and restart this repo at anytime when agent swarm drifts.

## Status

This repository is in its infrastructure bootstrap stage. The `modsec` crate is an empty Rust 2024 library; it does not yet implement an engine or expose a public API. No compatibility claims are made at this stage.


Opal has a permanent end-to-end audit-comparability regression using two local persistent synthetic workers (no external engine or downloads). Run `cargo build --locked --manifest-path verification/opal/Cargo.toml`, then from `verification/opal`:

```sh
python3 tests/audit-comparability-cli.py target/debug/opal-diff
```

## Build and test

Requires a stable Rust toolchain; formatting uses nightly rustfmt.

```sh
RUSTFLAGS=-Dwarnings cargo build --workspace --locked
RUSTFLAGS=-Dwarnings cargo test --workspace --locked
RUSTFLAGS=-Dwarnings cargo doc --workspace --no-deps --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

Dependency-policy checks use `cargo deny check advisories licenses sources`.
Line coverage is currently not applicable: the bootstrap library contains no
executable logic or tests. Coverage will be tracked as implementation is added.
