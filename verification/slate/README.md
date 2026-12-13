# Slate differential harness

Slate is a verification-only JSONL batch comparator. It launches one persistent actual adapter and one persistent reference adapter; each accepts one compact v1 case per line and returns exactly one JSON observation per line. Adapter stderr is reserved for diagnostics. The harness retains the original decoded case and both raw observations for every discrepancy, alongside semantic normalized forms. Non-equal rejection reasons, logs and later observations remain significant. Adapter failure is not equality.

The command is `slate-diff ACTUAL_COMMAND REFERENCE_COMMAND [EVIDENCE_DIR]`; stdin is a stream of v1 cases. The adapter transport is deliberately external so the production engine has no dependency on Slate. The official reference adapter must link explicitly to `/usr/local/lib/libmodsecurity.so.3` (not the system copy), verify `MODSECURITY_VERSION == 3.0.17` at startup, and use the public API only. It must isolate state per case and support ordered transactions inside one case. No reference adapter is currently included: this is a known bootstrap gap, and the tool must not be represented as end-to-end compatible until that adapter and a real candidate adapter are supplied.

Normalization currently removes only object keys named `timestamp`, `memory_address`, or prefixed `volatile_`; preserve raw output for audit. Expand exclusions only with documented semantic justification. No reducer is yet implemented; discrepancy evidence is retained verbatim pending that component. Unsupported input must be rejected by adapters, never silently treated as a pass.

## Development

Run `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and `cargo llvm-cov --locked --all-targets`. Rust dependencies are pinned in Cargo.lock. Rust sources contain no unsafe code.

## 中文

Slate 是仅用于验证的 JSONL 批量差异比较器。它启动一个持久运行的被测端适配器和一个参考端适配器；每个适配器每行接收一个紧凑 v1 用例，并每行返回一个 JSON 观测结果。标准错误仅用于诊断。对于每项差异，工具保留原始解码用例、双方原始观测和语义规范化结果。拒绝原因、日志和后续观测不一致仍然是差异。适配器失败绝不等同于行为相同。

命令为 `slate-diff ACTUAL_COMMAND REFERENCE_COMMAND [EVIDENCE_DIR]`，标准输入为 v1 用例流。适配器接口独立于生产引擎，生产引擎不得依赖 Slate。官方参考适配器必须明确链接 `/usr/local/lib/libmodsecurity.so.3`（而非系统版本），启动时校验 `MODSECURITY_VERSION == 3.0.17`，且仅使用公开 API。每个用例须隔离状态，并支持同一用例内按序执行多个事务。目前尚未包含参考适配器，这是明确的引导阶段缺口；在提供真实候选适配器与参考适配器并完成端到端测试之前，不得宣称兼容性验证已完成。

当前规范化仅移除名为 `timestamp`、`memory_address` 或以 `volatile_` 开头的对象键，并保留原始输出供审计。仅在有语义依据并记录后才可扩展排除项。目前尚未实现缩减器；在该组件完成前，差异证据按原样保存。适配器必须拒绝不支持的输入，不得将其静默视为通过。

## Dependency provenance / 依赖来源

Direct dependencies are serde 1.0.230 and serde_json 1.0.157. The committed lockfile also includes transitive crates. Before accepting this workspace, verify every locked crate's `pubtime` in the crates.io sparse index and retain timestamp evidence showing it was published more than 336 hours before introduction; also run `cargo audit` and `cargo deny`. These checks are currently outstanding and are not claimed as passed.
