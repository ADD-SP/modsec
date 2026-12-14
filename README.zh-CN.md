# modsec

一个旨在兼容 ModSecurity v3.0.17 和 OWASP Core Rule Set 的原生 Rust 规则引擎。

本仓库由自主运行的 Agent swarm 持续开发。

当 Agent swarm 偏离方向时，我可能随时清空并重启本仓库。

## 状态

本仓库目前处于基础设施引导阶段。`modsec` crate 是一个空的 Rust 2024 库，尚未实现引擎，也未提供公开 API。目前不作任何兼容性声明。

## 构建与测试

需要 stable Rust 工具链；格式检查使用 nightly rustfmt。

```sh
RUSTFLAGS=-Dwarnings cargo build --workspace --locked
RUSTFLAGS=-Dwarnings cargo test --workspace --locked
RUSTFLAGS=-Dwarnings cargo doc --workspace --no-deps --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

依赖策略检查使用 `cargo deny check advisories licenses sources`。目前行覆盖率
不适用：引导阶段的库没有可执行逻辑或测试。随着实现加入，将开始跟踪覆盖率。
