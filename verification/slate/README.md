# Slate differential harness

Slate is a verification-only JSONL batch comparator. It launches one persistent actual adapter and one persistent reference adapter; each accepts one compact v1 case per line and returns exactly one JSON observation per line. Adapter stderr is reserved for diagnostics. The harness retains the original decoded case and both raw observations for every discrepancy, alongside semantic normalized forms. Non-equal rejection reasons, logs and later observations remain significant. Adapter failure is not equality.

The command is `slate-diff ACTUAL_COMMAND REFERENCE_COMMAND [EVIDENCE_DIR]`; stdin is a stream of v1 cases. The adapter transport is deliberately external so the production engine has no dependency on Slate. `reference.cpp` provides a persistent public-API reference executable; compile it explicitly against `/usr/local/lib/libmodsecurity.so.3`, with `/usr/local/lib` runtime path. The binary checks the header version. Both adapters were built and driven together against synthetic cases on 2026-12-13; an equivalent configuration-only case compared equal, and a rule-generated log difference was captured and replayed by the transaction reducer. This is tool plumbing evidence only, not compatibility validation. Observable reference transaction coverage remains incomplete.

Normalization currently removes only object keys named `timestamp` or `time_stamp`; ordered arrays and all other values remain significant. Raw output is preserved for audit. Timestamp removal does not collapse events or their ordering. Transaction reduction replays the same case against both persistent adapters, requires the same first differing path and leaf values, and never reduces a nonempty stream to zero transactions. A live run confirmed the mismatch remains after replay; the current semantic signature is intentionally conservative and may prevent reduction when a mismatch moves to a different transaction index. Unsupported input must be rejected by adapters, never silently treated as a pass.

## Development

Run `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and `cargo llvm-cov --locked --all-targets`. Rust dependencies are pinned in Cargo.lock. Rust sources contain no unsafe code.

## 中文

Slate 是仅用于验证的 JSONL 批量差异比较器。它启动一个持久运行的被测端适配器和一个参考端适配器；每个适配器每行接收一个紧凑 v1 用例，并每行返回一个 JSON 观测结果。标准错误仅用于诊断。对于每项差异，工具保留原始解码用例、双方原始观测和语义规范化结果。拒绝原因、日志和后续观测不一致仍然是差异。适配器失败绝不等同于行为相同。

命令为 `slate-diff ACTUAL_COMMAND REFERENCE_COMMAND [EVIDENCE_DIR]`，标准输入为 v1 用例流。适配器接口独立于生产引擎，生产引擎不得依赖 Slate。官方参考适配器必须明确链接 `/usr/local/lib/libmodsecurity.so.3`（而非系统版本），启动时校验 `MODSECURITY_VERSION == 3.0.17`，且仅使用公开 API。每个用例须隔离状态，并支持同一用例内按序执行多个事务。目前尚未包含参考适配器，这是明确的引导阶段缺口；在提供真实候选适配器与参考适配器并完成端到端测试之前，不得宣称兼容性验证已完成。

当前规范化仅移除名为 `timestamp` 或 `time_stamp` 的对象键；数组顺序及其他所有值均保持显著性，并保留原始输出供审计。移除时间戳不会合并事件或改变其顺序。事务缩减器会通过同一对持久适配器重放候选输入，并要求差异路径及叶值保持一致，且不会将非空事务流缩减为空。现场运行证实重放后仍有差异；当前语义签名较保守，如果差异移动到不同事务索引，可能阻止缩减。适配器必须拒绝不支持的输入，不得将其静默视为通过。

## Dependency provenance / 依赖来源

Direct dependencies pinned by this workspace are serde 1.0.219 and serde_json 1.0.28. The committed lockfile also includes transitive crates. Every locked crate still requires a per-version `pubtime` check from the crates.io sparse index and retained evidence showing publication more than 336 hours before introduction; `cargo audit` and `cargo deny` also remain required. Dependency-age evidence and current audit/deny results have not yet been recorded.

## Current status / 当前状态

This is an incomplete bootstrap comparator, not an approved verification tool. `candidate.rs` and `build-candidate.sh` form an optional bridge compiled against a separately supplied engine checkout (`MODSEC_SOURCE`); the checkout is not committed or used as a Slate dependency. On 2026-12-13, the bridge compiled successfully against the Driver-supplied API snapshot and the C++ reference compiled with `pkg-config` resolving ModSecurity 3.0.17; `ldd` confirmed `/usr/local/lib/libmodsecurity.so.3`, and a reference smoke case returned a load and transaction outcome. This only validates adapter startup and serialization. The bridge maps phases, basic request/response bytes, logs, TX values, status and intervention, but its observations do not yet match the reference schema and its TX probes are only phase-boundary TX collection lookups. The API bridge cannot faithfully report persistent collections between transactions, connection metadata, all host effects or all rejection details. It therefore cannot establish cross-transaction equivalence and is not complete enough for formal verification. Do not treat smoke output as compatibility evidence. Generated streams, dependency-age evidence, audit/deny, coverage and a fully faithful candidate adapter remain outstanding.

当前项目仍是未完成的引导期比较器，不是已批准的验证工具。已提供公开 API 参考适配器和基于独立 engine checkout 构建的候选桥接程序。2026-12-13 已成功编译候选桥接及官方参考适配器，`ldd` 确认运行时加载 `/usr/local/lib/libmodsecurity.so.3`，参考端合成 smoke case 返回规则加载和事务结果。这仅证明启动与序列化，不是兼容性证据。双方观测 schema 已针对简单等价用例对齐；候选侧 TX 探针可在 phase 边界采样，参考侧目前只能在事务完成后通过公开 TX 集合查询，故两端不能证明具有相同的逐阶段历史。跨事务持久集合、连接元数据及所有宿主可见效果仍未完整覆盖。现场 reducer 重放已捕获规则日志差异并保留原始观测，但缩减器采用保守差异签名，差异位置改变时可能停止缩减。生成流、依赖年龄证据、audit/deny、覆盖率及完整候选适配器仍未完成。不得把 smoke 或工具自测视为正式兼容性验证。
