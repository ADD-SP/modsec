# modsec

A native Rust rule engine aiming for compatibility with ModSecurity v3.0.17 and the OWASP Core Rule Set. The project is under active development; compatibility is a goal, not a claim of current conformance.

## Build and test / 构建与测试

Requirements: Rust stable for builds and tests, plus nightly rustfmt for formatting.

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo +nightly fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

依赖：稳定版 Rust 用于构建和测试，nightly 工具链用于格式检查。

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo +nightly fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The initial workspace contains only an empty library scaffold. No engine functionality or compatibility verification is implemented yet. Review [CONTRIBUTING.md](CONTRIBUTING.md) for dependency and quality policy.

当前工作区仅包含空库脚手架，尚未实现引擎功能或兼容性验证。依赖与质量规范见 [CONTRIBUTING.md](CONTRIBUTING.md)。

### 当前状态

本仓库目前仅完成基础设施引导。尚无引擎 API、解析器、规则执行、兼容性测试或覆盖率结果。不得将脚手架检查通过解读为已兼容 ModSecurity。
