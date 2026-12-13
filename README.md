# modsec

English | [简体中文](README.zh-CN.md)

This repository is the bootstrap for an independent Rust implementation targeting observable compatibility with ModSecurity v3.0.17. It currently contains workspace infrastructure only: there is no engine, public API, or runtime dependency yet.

## Requirements

- Stable Rust with Cargo; the workspace uses Rust edition 2024.
- No third-party dependencies are currently declared.

## Build and checks

Run from the repository root:

```sh
cargo check --workspace --locked
cargo test --workspace --locked
```

The workspace is intentionally empty until a separately scoped crate is added. See [Bootstrap validation](docs/bootstrap-validation.md) for checks deferred because validation tools are not yet available.

## Project documentation

- [Bootstrap validation record](docs/bootstrap-validation.md)
- [中文说明](README.zh-CN.md)
