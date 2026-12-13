# 构建与开发

## 环境要求

安装支持 Rust 2024 Edition 的稳定版 Rust（Rust 1.85 或更新版本），并安装 nightly 以运行格式检查。本引导阶段没有第三方依赖，并提交了 `Cargo.lock`。

## 命令

在仓库根目录运行：

```sh
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

当前工作区仅包含空的 `modsec-syntax` 库，因此这些命令只验证项目脚手架，不构成引擎或兼容性验证。新增的 `verification/` 和 `tools/` 会被排除，届时须独立构建和测试。
