# Development policy

## Dependencies

Do not add a dependency until it is needed. Before adding or upgrading any Rust crate, verify that the exact release has been published for more than 336 hours, including transitive, build, and development dependencies. Commit `Cargo.lock`; explain each new dependency and its purpose in the pull request. Prefer maintained crates and pure Rust where compatibility and performance are comparable. Keep verification-only dependencies out of production dependencies. Re-run affected compatibility checks after dependency upgrades.

Use `cargo audit` for known vulnerabilities and `cargo deny check` for dependency licenses and sources. Install these tools separately; they are not workspace dependencies.

## Quality checks

Run the commands in the root README. Production compilation and Clippy must use `-D warnings`; do not silence lints globally. Public APIs require English Rustdoc. Prefer safe Rust; any future unsafe code requires the safety contract, `// SAFETY:` rationale, and independent verification specified by the project mission.

Use `cargo llvm-cov --workspace --all-targets` to inspect line coverage as functionality and tests are added. Coverage is reported during development; final acceptance thresholds are specified in the project mission.

## Current status

This repository is an infrastructure bootstrap. It does not yet provide an engine API, parser, rule execution, compatibility tests, or coverage results. Do not interpret successful scaffold checks as ModSecurity compatibility.

## 依赖

仅在确有需要时添加依赖。添加或升级 Rust crate 前，确认确切版本的发布时间超过 336 小时，涵盖传递、构建和开发依赖。提交 `Cargo.lock`；在 PR 中说明每项新增依赖及用途。兼容性和性能相当时优先选择维护活跃的 crate 和纯 Rust 实现。验证专用依赖不得列为生产依赖。依赖升级后重新运行受影响的兼容性检查。

使用 `cargo audit` 检查已知漏洞，使用 `cargo deny check` 检查依赖许可证和来源。单独安装这些工具；它们不是工作区依赖。

## 质量检查

运行根 README 中的命令。生产代码编译和 Clippy 检查必须使用 `-D warnings`；不得全局屏蔽 lint。公开 API 必须提供英文 Rustdoc。优先使用安全 Rust；未来任何 unsafe 代码均须遵守项目任务书规定的安全契约、`// SAFETY:` 理由及独立验证要求。

随着功能和测试增加，使用 `cargo llvm-cov --workspace --all-targets` 检查行覆盖率。开发期间报告覆盖率；最终验收门槛见项目任务书。

## 当前状态

本仓库目前仅完成基础设施引导。尚无引擎 API、解析器、规则执行、兼容性测试或覆盖率结果。不得将脚手架检查通过解读为已兼容 ModSecurity。

## 依赖

仅在确有需要时添加依赖。添加或升级 Rust crate 前，确认确切版本的发布时间超过 336 小时，涵盖传递、构建和开发依赖。提交 `Cargo.lock`；在 PR 中说明每项新增依赖及用途。兼容性和性能相当时优先选择维护活跃的 crate 和纯 Rust 实现。验证专用依赖不得列为生产依赖。依赖升级后重新运行受影响的兼容性检查。

使用 `cargo audit` 检查已知漏洞，使用 `cargo deny check` 检查依赖许可证和来源。单独安装这些工具；它们不是工作区依赖。

## 质量检查

运行根 README 中的命令。生产代码编译和 Clippy 检查必须使用 `-D warnings`；不得全局屏蔽 lint。公开 API 必须提供英文 Rustdoc。优先使用安全 Rust；未来任何 unsafe 代码均须遵守项目任务书规定的安全契约、`// SAFETY:` 理由及独立验证要求。

随着功能和测试增加，使用 `cargo llvm-cov --workspace --all-targets` 检查行覆盖率。开发期间报告覆盖率；最终验收门槛见项目任务书。

## 当前状态

本仓库目前仅完成基础设施引导。尚无引擎 API、解析器、规则执行、兼容性测试或覆盖率结果。不得将脚手架检查通过解读为已兼容 ModSecurity。
