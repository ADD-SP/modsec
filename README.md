# modsec

A native Rust rule engine aiming for compatibility with ModSecurity v3.0.17 and OWASP CRS 4.31.0.

## Build and test (English)

This repository uses a Cargo workspace and Rust Edition 2024. Install a stable Rust toolchain (1.85 or newer), then run from the repository root:

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo deny check
cargo +nightly llvm-cov --workspace --doctests --summary-only
```

The initial `modsec` library is an empty, safe scaffold. It has no third-party dependencies; engine functionality will be added incrementally. A crate-level Rustdoc example and an integration smoke test compiled as a separate consumer crate verify that downstream code can import and link the library. The dependency policy is configured in `deny.toml`. Coverage uses nightly because doctest coverage is unstable in `cargo-llvm-cov`.

## 构建与测试（中文）

本仓库使用 Cargo workspace 和 Rust Edition 2024。请安装稳定版 Rust（1.85 或更高版本），然后在仓库根目录运行：

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo deny check
cargo +nightly llvm-cov --workspace --doctests --summary-only
```

当前的 `modsec` 库是一个空的安全代码脚手架，没有第三方依赖；引擎功能将逐步添加。crate 级 Rustdoc 示例和作为独立消费者 crate 编译的集成冒烟测试用于验证下游代码能够导入并链接该库。依赖策略配置在 `deny.toml` 中。由于 `cargo-llvm-cov` 的文档测试覆盖功能尚不稳定，覆盖率命令使用 nightly 工具链。
