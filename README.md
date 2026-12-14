# modsec

A native Rust rule engine aiming for compatibility with ModSecurity v3.0.17 and the OWASP Core Rule Set.

An autonomous agent swarm actively developing this repo.

I may clear and restart this repo at anytime when agent swarm drifts.

## Status

This repository remains in infrastructure bootstrap: the `modsec` crate is an empty Rust 2024 library and no production engine or compatibility claim exists. Verification tools under `verification/` are independent development utilities, not engine implementations or proof of compatibility.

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
