# Slate differential harness

Slate is a verification-only JSONL batch comparator. It launches one persistent actual adapter and one persistent reference adapter; each accepts one compact v1 case per line and returns exactly one JSON observation per line. Adapter stderr is reserved for diagnostics. The harness retains the original decoded case and both raw observations for every discrepancy, alongside semantic normalized forms. Non-equal rejection reasons, logs and later observations remain significant. Adapter failure is not equality.

The command is `slate-diff ACTUAL_COMMAND REFERENCE_COMMAND [EVIDENCE_DIR]`; stdin is a stream of v1 cases. The adapter transport is deliberately external so the production engine has no dependency on Slate. `reference.cpp` provides a persistent public-API reference executable; compile it explicitly against `/usr/local/lib/libmodsecurity.so.3`, with `/usr/local/lib` runtime path. The binary checks the header version. At present it is a scaffold and its observable transaction coverage is incomplete; do not treat it as a complete reference adapter or claim end-to-end verification until this is remedied and a real candidate adapter exists.

Normalization currently removes only object keys named `timestamp`, `memory_address`, or prefixed `volatile_`; preserve raw output for audit. Expand exclusions only with documented semantic justification. Transaction reduction replays the same case against both persistent adapters, requires the same first differing path and leaf values, and never reduces a nonempty stream to zero transactions. Unsupported input must be rejected by adapters, never silently treated as a pass.

## Development

Run `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and `cargo llvm-cov --locked --all-targets`. Rust dependencies are pinned in Cargo.lock. Rust sources contain no unsafe code.

## 中文

Slate 是仅用于验证的 JSONL 批量差异比较器。它启动一个持久运行的被测端适配器和一个参考端适配器；每个适配器每行接收一个紧凑 v1 用例，并每行返回一个 JSON 观测结果。标准错误仅用于诊断。对于每项差异，工具保留原始解码用例、双方原始观测和语义规范化结果。拒绝原因、日志和后续观测不一致仍然是差异。适配器失败绝不等同于行为相同。

命令为 `slate-diff ACTUAL_COMMAND REFERENCE_COMMAND [EVIDENCE_DIR]`，标准输入为 v1 用例流。适配器接口独立于生产引擎，生产引擎不得依赖 Slate。官方参考适配器必须明确链接 `/usr/local/lib/libmodsecurity.so.3`（而非系统版本），启动时校验 `MODSECURITY_VERSION == 3.0.17`，且仅使用公开 API。每个用例须隔离状态，并支持同一用例内按序执行多个事务。目前尚未包含参考适配器，这是明确的引导阶段缺口；在提供真实候选适配器与参考适配器并完成端到端测试之前，不得宣称兼容性验证已完成。

当前规范化仅移除名为 `timestamp`、`memory_address` 或以 `volatile_` 开头的对象键，并保留原始输出供审计。仅在有语义依据并记录后才可扩展排除项。目前尚未实现缩减器；在该组件完成前，差异证据按原样保存。适配器必须拒绝不支持的输入，不得将其静默视为通过。

## Dependency provenance / 依赖来源

Direct dependencies pinned by this workspace are serde 1.0.219 and serde_json 1.0.140. The committed lockfile also includes transitive crates. Every locked crate still requires a per-version `pubtime` check from the crates.io sparse index and retained evidence showing publication more than 336 hours before introduction; `cargo audit` and `cargo deny` also remain required. Prior scaffold notes report audit advisories and a deny license failure; those findings have not been resolved or re-run in this continuation.

## Current status / 当前状态

This is an incomplete bootstrap comparator, not an approved verification tool. `candidate.rs` and `build-candidate.sh` form an optional bridge compiled against a separately supplied engine checkout (`MODSEC_SOURCE`); the checkout is not committed or used as a Slate dependency. The bridge maps phases, basic request/response bytes, logs, TX values, status and intervention to observations, but the current public façade lacks phase return codes, persistent collections between transactions, probe registration, connection metadata, and many host effects. It therefore fails closed for probes and cannot establish cross-transaction equivalence; its observations are not complete enough for formal verification. Smoke testing confirmed candidate execution but exposed deliberate incomparable output schema versus reference, and does not establish compatibility. Do not treat this as end-to-end compatibility evidence. Generated streams, dependency-age evidence, audit/deny, coverage and a fully faithful candidate adapter remain outstanding.

当前项目仍是未完成的引导期比较器，不是已批准的验证工具。虽已提供公开 API 参考适配器源码，但尚未完整覆盖输入和可观察效果，且没有候选适配器、完整协议校验或生成用例支持。单元测试覆盖缩减锚定及非空事务保留，但未覆盖真实参考端与依赖输入的 mock 端的持久化端到端测试。不得将缺失的适配器输出、格式错误的用例或工具错误解释为相同。覆盖率、依赖发布年龄证据和 cargo audit/deny 检查仍待完成。尚无任何兼容性结论。
