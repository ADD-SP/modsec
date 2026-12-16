# REPEAT-PHASE-LOG-001 — repeated response-phase execution

## English

- Category/status: one semantic-difference root; phase 3 has an explicit opt-in remedy. Phases 4/5 are observed but not implemented by this increment.
- Root: v3.0.17's public phase entry points execute the ruleset on every invocation. Rust's ordinary phase runner guards repeated calls after its processed bit. This is execution policy, not merely duplicate-log retention. Rust preserves the once-only default contract and supplies `Transaction::reprocess_response_headers` for a host that intentionally invokes phase 3 natively more than once; it reevaluates against the original immutable inputs without reopening attachment.
- Native evidence: participant's isolated local v3.0.17 measurement, source/release hashes, environment and raw outcomes are in artifact `4c652827-1789-418f-a18f-c15ab7134887`. Exact original fixture is `original.conf`; reduced phase-3 fixture `isolated-3.conf`; state-effect fixture `effect-3.conf`; raw positive/miss interleaved phase output `native-effect-3-12334455.out`. Native result: adjacent phase-3 pass/log matches retain rule 963103 twice; TX count/label transitions from `1;seedquince` to `2;seedquincequince`; misses retain `0;seed`. No input is replaced between calls.
- Rust regression: `cargo test --locked -p modsec --test phase_call_observer` includes default-once and explicit replay tests, paired positive/miss/fresh state controls, same-phase and later-phase TX readback, retained message IDs/logdata, and typed observer per-transaction phase-3 ordinals. Existing legacy observer, error-classification and panic-containment tests remain.
- Reproduce: `CARGO_TARGET_DIR=/tmp/t1614-target cargo test --locked -p modsec --test phase_call_observer`. Native reference rerun is documented in the artifact README (`cd /tmp/t1614-native && ./run.sh`). Rust source version is repository revision `622369056120af5b2362ea3e8182126fad5f3e73` plus this PR's follow-up; native runtime/pkg-config 3.0.17, source files byte-identical to release tarball SHA256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
- Limitations: the reference measurement was supplied by participating designer, not an independent verification. This focused Rust regression independently verifies the scoped API behavior, not full reference equivalence or phases 4/5. No intervention, security/adversarial tests, live traffic, external data, or instrumentation.

## 中文

- 类别/状态：单一语义差异根因；第 3 阶段提供显式选择性修复。本次未实现已观察到的第 4/5 阶段重复执行。
- 根因：v3.0.17 的公开阶段入口每次调用都会执行规则集；Rust 普通阶段执行器在处理标记设置后会阻止重复调用。这是执行策略差异，不只是重复保留日志。Rust 保留默认仅一次的契约，并为确实要像原生接口那样再次调用阶段 3 的宿主提供 `Transaction::reprocess_response_headers`；它基于原不可变输入重新求值，不重新开放输入附件。
- 原版证据：参与设计者在隔离环境对本地 v3.0.17 的实测、源码/发布版哈希、环境和原始结果见工件 `4c652827-1789-418f-a18f-c15ab7134887`。`original.conf` 为完整原例，`isolated-3.conf` 为阶段 3 缩减例，`effect-3.conf` 为状态效果例，`native-effect-3-12334455.out` 为正例/未命中交错重复阶段调用的原始输出。原版相邻重复阶段 3 调用保留两条 963103 pass/log 消息；TX 计数/标签从 `1;seedquince` 变为 `2;seedquincequince`；未命中保持 `0;seed`。调用间未替换输入。
- Rust 回归：`cargo test --locked -p modsec --test phase_call_observer` 覆盖默认仅一次与显式重放、正例/未命中/新事务状态控制、同阶段和后续阶段 TX 读回、消息 ID/logdata，以及按事务区分的类型化阶段 3 调用序号。既有旧式观察器、错误分类和 panic 隔离测试仍保留。
- 复现：`CARGO_TARGET_DIR=/tmp/t1614-target cargo test --locked -p modsec --test phase_call_observer`。原版复跑命令见工件 README（`cd /tmp/t1614-native && ./run.sh`）。Rust 来源为仓库修订 `622369056120af5b2362ea3e8182126fad5f3e73` 加本 PR 后续；原版运行时/pkg-config 为 3.0.17，相关源码与 SHA256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50` 发布归档逐字节一致。
- 局限：原版测量由参与设计者提供，非独立验证。本范围 Rust 回归独立检查所加 API 行为，不宣称完整等价或覆盖第 4/5 阶段。未进行干预、安全/对抗测试、真实流量、外部数据或插桩。
