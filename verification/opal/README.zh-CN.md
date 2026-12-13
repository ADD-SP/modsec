# Opal 差异验证工具

Opal 是隔离的验证工作区；生产 crate 不得依赖它。Rust 程序提供差异比较框架。参考适配器通过 ModSecurity 公共 C++ API 工作；目前尚无真实 Rust 候选适配器，因此合成测试仅验证工具流程，不能证明兼容性。

## 适配器协议

运行 `opal-diff ACTUAL_ADAPTER REFERENCE_ADAPTER`。两个进程在整个批次中各启动一次并保持运行。每行 stdin 输入一个 v1 JSON 用例，stdout 每行输出一个紧凑 JSON 响应；诊断信息写入 stderr。不得省略观测，必须显式报告失败。每个用例使用全新引擎状态，事务按输入顺序处理。结果须包含请求 id、引擎身份/版本、规则加载接受或拒绝及原因、逐事务生命周期结果、有序语义事件（包括日志/干预）、阶段边界探针和持久集合观测。原始观测与规范化观测均须保留。观测缺失或格式错误必须视为错误，不能判为相同。

程序从 stdin 读取 JSONL，并在输出中保留解析后的原始输入。字节值采用 UTF-8 字符串或整数数组。参考适配器通过 RUNPATH 链接 `/usr/local` 的 ModSecurity。使用 `ldd` 核对运行时链接，并通过 `whoAmI()` 核实身份；仅凭 `pkg-config` 不够。参考端通过公开 TX collection API 支持各阶段边界的 `TX:key` 观测。禁止插桩和网络目标。

## 差异结果格式（v1）

每行输入对应一个 JSON 对象。`status` 为 `equal`、`different`、`inconclusive`、`unsupported`、`invalid_input` 或 `execution_error`。只有两端均返回完整结果且结果相等时才是 `equal`。可执行的比较保留可重放的原始 `input`、`actual_raw`、`reference_raw`、`actual_normalized`、`reference_normalized` 和不同的 JSON Pointer 路径 `category`。若为已确认的 `different`，`minimized_input` 是缩减器生成的可重放候选；其他状态为 null。不支持的输入、格式错误或不完整的适配器响应、启动失败及执行失败均不得判为相同。`id` 仅回显为元数据，不用于去重。

规范化比较规则接受状态、有序 `transactions`，以及存在时的 `error`。适配器特有的成功规则计数和诊断文字不参与语义相等性比较；完整拒绝诊断保存在原始结果中。仅对狭窄的共享公开分类作联合拒绝判定：候选端 `Compile: Directive` 与参考端 `Invalid input:` 对应未知指令拒绝；对应语法错误标签也可识别。已识别但类别不一致时为 `inconclusive`；未知或含糊诊断也始终为 `inconclusive`，文字相同本身不能证明语义相同。接受状态不一致仍是差异。适配器须在相关字段中表达生命周期返回值、干预、有序日志/事件、阶段边界探针及跨事务观测；工具不会推断被省略的副作用。引擎/版本标签不比较，但原始结果始终保留。批量运行或重放时，将 JSONL 输入管道传给 `opal-diff ACTUAL REFERENCE`，并分别保存 stdout JSONL 证据与 stderr。`tests/live-reference.sh` 只验证官方参考端与合成差异/缩减流程，不代表兼容性结论。

## 当前状态与已知缺口

已实现：JSONL 驱动、失败关闭的传输校验、原始输入/结果、持久适配器、JSON 语义比较、保持相同差异路径的结构缩减、公开 API C++ 参考适配器、阶段边界 TX 集合探针和依赖输入的合成候选测试。真实候选端桥接、更丰富的规范化、证据归档/重放、生成流和测试语料仍未实现。在线测试仅证明参考行为及工具流程，不代表候选端兼容性。当前版本尚不能用于正式验证或审查签署。

## 开发

在本目录执行：`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`。提交 Cargo.lock。依赖变更时，记录每个锁定包在 index.crates.io 的 `pubtime`，并证明其发布时间超过 336 小时。

## 依赖发布时间审计（2026-12-13）

已逐一将 `Cargo.lock` 中每个 registry crate 与 `index.crates.io` 稀疏索引中的精确 `pubtime` 核对，全部超过 336 小时。锁定包及发布时间：itoa 1.0.19（2026-11-09）、memchr 2.7.6（2025-09-25）、proc-macro2 1.0.107（2026-07-19）、quote 1.0.47（2026-07-19）、ryu 1.0.23（2026-02-08）、serde 1.0.220（2025-09-13）、serde_core 1.0.220（2025-09-13）、serde_derive 1.0.220（2025-09-13）、serde_json 1.0.145（2025-09-14）、syn 2.0.119（2026-07-15）、unicode-ident 1.0.27（2026-10-12）。最小包龄超过 833 小时。

`tests/live-reference.sh` 使用合成候选端测试批处理、差异发现和缩减流程，不是兼容性验证。

## 候选引擎桥接器（仅作者烟测）

`candidate.rs` 是外部适配器，通过显式提供的源码检出构建：`OPAL_ENGINE_SOURCE=/path/to/checkout ./build-candidate.sh`。桥接器不属于生产 crate，以单个持久 JSONL 进程运行；每个用例编译新的引擎，并按顺序处理事务。当前 API 无法表示主机 IP/端口、等待时间，也无法提供阶段边界探针；遇到这些输入会明确拒绝。它也无法模拟跨事务持久集合或官方审计日志语义，因此不足以得出正式兼容性结论。请求/响应体分块会合并为 API 的完整 body 输入。合成运行仅检查传输管线。


Candidate adapter note: The current public candidate API exposes selected `TX:key` values after each public phase, but lacks cross-transaction persistent collection behavior and official audit-log semantics. Host input it cannot represent is rejected, not silently approximated.


Candidate adapter note: The current public candidate API exposes selected `TX:key` values after each public phase, but lacks cross-transaction persistent collection behavior and official audit-log semantics. Host input it cannot represent is rejected, not silently approximated.
