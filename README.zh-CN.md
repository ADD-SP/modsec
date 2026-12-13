# modsec

[English](README.md) | 简体中文

本仓库是一个独立 Rust 实现的引导骨架，目标是与 ModSecurity v3.0.17 的可观察行为兼容。目前仅包含工作区基础设施：尚无引擎、公开 API 或运行时依赖。

## 要求

- 安装稳定版 Rust 和 Cargo；工作区使用 Rust 2024 Edition。
- 当前未声明任何第三方依赖。

## 构建与检查

在仓库根目录运行：

```sh
cargo check --workspace --locked
cargo test --workspace --locked
```

在单独确定 crate 范围前，工作区有意保持为空。由于验证工具尚未就绪而延期的检查，见[引导阶段验证记录](docs/bootstrap-validation.md)。

## 项目文档

- [引导阶段验证记录](docs/bootstrap-validation.md)
- [English](README.md)
