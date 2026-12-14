# Opal 差异验证工具

Opal 是隔离的验证工作区；生产 crate 不得依赖它。Rust 程序提供差异比较框架。参考适配器通过 ModSecurity 公共 C++ API 工作。下文历史描述写成后，`candidate.rs` 已成为真实适配器，可针对提供的引擎检出通过其公开 Rust API 构建。现在新增的有限实时配对回归会执行两端适配器；它仅是合成作者烟测证据，不是正式兼容性验证。

## 适配器协议

运行 `opal-diff ACTUAL_ADAPTER REFERENCE_ADAPTER`。两个进程在整个批次中各启动一次并保持运行。每行 stdin 输入一个 v1 JSON 用例，stdout 每行输出一个紧凑 JSON 响应；诊断信息写入 stderr。不得省略观测，必须显式报告失败。每个用例使用全新引擎状态，事务按输入顺序处理。结果须包含请求 id、引擎身份/版本、规则加载接受或拒绝及原因、逐事务生命周期结果、有序语义事件（包括日志/干预）、阶段边界探针和持久集合观测。原始观测与规范化观测均须保留。观测缺失或格式错误必须视为错误，不能判为相同。

程序从 stdin 读取 JSONL，并在输出中保留解析后的原始输入。字节输入采用 UTF-8 字符串或 0..=255 整数数组；错误字节值和错误形状的 header pair 均显式返回 `invalid_input`，不会被替换或丢弃。`byte_hex` 仅用于输出非 UTF-8 字节观测，不是可接受的重放输入；请重放结果中保留的原始输入。参考适配器通过 RUNPATH 链接 `/usr/local` 的 ModSecurity。使用 `ldd` 核对运行时链接，并通过 `whoAmI()` 核实身份；仅凭 `pkg-config` 不够。参考端通过公开 TX collection API 支持各阶段边界的 `TX:key` 观测。禁止插桩和网络目标。

## 差异结果格式（v1）

每行输入对应一个 JSON 对象。`status` 为 `equal`、`different`、`inconclusive`、`unsupported`、`invalid_input` 或 `execution_error`。只有两端均返回完整结果且结果相等时才是 `equal`。适配器请求有时限；在 Unix 上，适配器运行于独立进程组，失败或超时时会终止工作进程及其子进程并重启，释放继承的管道。格式错误响应、超时及适配器失败均为 `execution_error`，绝非行为差异或相等。可执行的比较保留可重放的原始 `input`、`actual_raw`、`reference_raw`、`actual_normalized`、`reference_normalized` 和不同的 JSON Pointer 路径 `category`。若为已确认的 `different`，`minimized_input` 是缩减器生成的可重放候选；其他状态为 null。不支持的输入及不完整响应均不得判为相同。`id` 仅回显为元数据，不用于去重。

规范化比较规则接受状态、有序 `transactions`，以及存在时的 `error`。适配器特有的成功规则计数和诊断文字不参与语义相等性比较；完整拒绝诊断保存在原始结果中。联合拒绝仅按狭窄的共享公开分类识别：未知指令、语法、配置和编译失败。已知同类别拒绝可忽略文字差异后比较相等；已知不同类别则比较为差异。任何无法识别或含糊的拒绝均为 `inconclusive`，绝不判为相等，即使两端都拒绝。分类器只识别适配器约定的诊断前缀；这不证明底层失败原因完全相同。接受状态不一致仍是差异。适配器须在相关字段中表达生命周期返回值、干预、有序日志/事件、阶段边界探针及跨事务观测；工具不会推断被省略的副作用。引擎/版本标签不比较，但原始结果始终保留。批量运行或重放时，将 JSONL 输入管道传给 `opal-diff ACTUAL REFERENCE`，并分别保存 stdout JSONL 证据与 stderr。`tests/live-reference.sh` 只验证官方参考端与合成差异/缩减流程，不代表兼容性结论。

## 当前状态与已知缺口

已实现：JSONL 驱动、失败关闭的传输校验、原始输入/结果、持久适配器、JSON 语义比较、保持相同差异路径的结构缩减、公开 API C++ 参考适配器、阶段边界 TX 集合探针、依赖输入的合成候选测试及源码构建的 Rust 候选桥接器。`tests/live-reference.sh` 仍仅验证流程。`tests/live-candidate-paired.sh` 会构建并运行两端真实适配器，执行四个固定合成用例（颜色/路径、真实语法拒绝、状态码与 TX 标记、阶段 1 提前 deny 与 TX 标记）。`evidence/live-candidate-paired.jsonl` 保存比较原始结果。观测状态（different、inconclusive、different、different）如实保留，不强制相等。提前 deny 断言两端生命周期 ID 为 `[1,2,3,7]`、探针阶段为 `[1,2,3]`，且均已交付 403 状态。`evidence/phase1-early-deny-legacy-reconstruction.json` 根据保留的原始观测重构旧验证器的 `execution_error`；它不是原先丢弃的输入或执行记录。上述均为范围有限的作者烟测，不是正式兼容性验证或审查签署。更丰富的规范化、生成流及语料仍未实现。候选集成仍是外置持久 JSONL 适配器；公开 API 无法提供的生命周期、审计日志或持久集合观测不得伪造。`evidence/persistent-state-gap.jsonl` 是较早候选版本上的历史证据，不能视为当前版本证据。引擎确切版本会影响结论；当前实时配对运行使用提供的 T-114 fixture，提交 `edfec3149582e12c5ab9503230057354a101f379`。

## 开发

在本目录执行：`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`。还须单独检查 Rust 适配器：`rustfmt +nightly --edition 2024 --check candidate.rs`；workspace 格式检查不包含该独立文件。提交 Cargo.lock。依赖变更时，记录每个锁定包在 index.crates.io 的 `pubtime`，并证明其发布时间超过 336 小时。

## 依赖发布时间审计（2026-12-13）

已逐一将 `Cargo.lock` 中每个 registry crate 与 `index.crates.io` 稀疏索引中的精确 `pubtime` 核对，全部超过 336 小时。锁定包及发布时间：itoa 1.0.19（2026-11-09）、memchr 2.7.6（2025-09-25）、proc-macro2 1.0.107（2026-07-19）、quote 1.0.47（2026-07-19）、ryu 1.0.23（2026-02-08）、serde 1.0.220（2025-09-13）、serde_core 1.0.220（2025-09-13）、serde_derive 1.0.220（2025-09-13）、serde_json 1.0.145（2025-09-14）、syn 2.0.119（2026-07-15）、unicode-ident 1.0.27（2026-10-12）。最小包龄超过 833 小时。

`tests/live-reference.sh` 使用合成候选端测试批处理、差异发现和缩减流程，不是兼容性验证。

### 阶段停止配对证据重放

运行 `OPAL_ENGINE_SOURCE=/tmp/engine ./tests/phase-stop-paired.sh`。授权的候选检出为 fixture73（ModSec development base73，提交 `313d912869d02baca0c2c8e20fcf876cc4aad9c2`），artifact `7b1b4cc8-fe42-4125-b6fb-8a844fe29b64`（SHA-256 `f5cfaa52c1bf174f6ce4b63c5674b8a6ccab92e20eb760f3ede51d621ed18c46`），解包至 `/tmp/engine` 并先运行 `cargo build --locked`。参考端要求 ModSecurity 3.0.17 且运行时链接 `/usr/local/lib/libmodsecurity.so.3`。两份 phase-stop JSONL 从适配器原始观测重新生成。此次 fixture73 的两个阻断阶段用例在生命周期、干预、审计中断/消息及日志上比较相等；单独翻转中断位的负向检查仍确认仅 `audit_interrupted` 不同。比较器原先错误要求第二个用例必须不相等，导致脚本失败；现改为对 fixture73 检查相等。仅为两个用例的作者烟测，不是正式兼容性验证或验证信用。

## 候选引擎桥接器（仅作者烟测）

`candidate.rs` 是外部适配器，通过显式提供的源码检出构建：`OPAL_ENGINE_SOURCE=/path/to/checkout ./build-candidate.sh`，不属于生产 crate。每个用例编译一个引擎，并在同一引擎上按顺序运行事务；适配器保留客户端/服务器端点元数据和有界等待。除阶段边界 TX 探针外，持久集合行为通过真实规则触发的服务器日志事件观测（不读取私有存储内部）。`tests/ip-views-sequence.sh` 在两端覆盖创建、递增、后续读取并匹配累积值、删除和删除后不存在。`tests/ip-expiry-sequence.sh` 在两端检查过期前存在、过期后不存在，以及不设过期时间的对照值仍保留。原始事件保留在适配器结果中，并由比较器与规范化观测并列保存。上述合成测试仅证明这些特定序列的适配器覆盖可用，不构成正式兼容性验证。`evidence/persistent-state-gap.jsonl` 是较早候选版本的历史证据，不代表当前构建。请求/响应体分块会合并为 API 的完整 body 输入。

对于 v1 候选输入，未提供 body 字段表示空 body；若提供该字段，则必须是字节分块数组（显式空值使用 `[]`），`null` 或其他结构均返回 `invalid_input`。其他有类型约束的字段也会拒绝格式错误的显式值，不会静默地当作未提供。`build-candidate.sh` 使用 Rust Edition 2024 编译；独立检查源码请运行 `rustfmt +nightly --edition 2024 --check candidate.rs`（不带 edition 参数的 rustfmt 默认旧版，导入排序规则不同）。

配对 schema-policy 夹具覆盖的是一组经过选择的嵌套字段、错误结构和有效对照；并未穷举所有嵌套可选字段、类型或边界组合。通过这些用例仅适用于已测范围，不应解释为穷尽式 schema 一致性证明。





### 运行时 JSON 依赖

验证器将 `serde_json` 固定为 `=1.0.28`。RustSec 公告 RUSTSEC-2026-0650、-0649 和 -0659 分别将 `<1.0.29`、`<1.0.131` 和 `<1.0.105` 列为不受影响版本范围。该精确版本于 2018-09-19 05:03:12 UTC 在 crates.io 发布，因此满足 14 天等待要求，无需豁免。修复版 1.0.157 于 2026-12-07 03:08:15 UTC 发布；应在 2026-12-21 03:08:15 UTC 后重新评估升级。`cargo audit` 仍须检查所有公告，不得忽略任何公告。使用 `cargo deny check` 检查许可证和来源策略。锁文件固定此依赖图。
v1 可执行输入采用封闭 schema：`v` 必须为整数 `1`，且必须提供 `rules` 和 `transactions`；仅允许 `id` 作为惰性元数据（若提供则必须是字符串）。未知顶层键或事务键、显式 null 和错误字段形状均为无效输入；省略的事务字段使用适配器协议规定的默认值。规则编译前即完成校验，避免把格式错误的用例误报为规则加载拒绝。两个适配器遵循相同策略。

参考端 `audit_logs` 直接取自真实的 `Transaction::m_rulesMessages`，与原始 `audit_raw` 及服务器回调 `logs` 分开保留。每项将 `RuleWithActions::m_ruleId` 映射为 `rule_id`，`RuleMessage::log()` 映射为 `log_message`，`getPhase()` 映射为从零开始的 `phase`，`m_severity` 映射为数值 `severity`，`m_isDisruptive` 映射为 `disruptive`。规则消息列表是引擎实际记录的消息；它不表示审计引擎配置状态，也不证明序列化审计记录已持久化。烟测：按上文构建参考端源码，然后在本目录运行 `python3 tests/reference-audit-smoke.py /tmp/opal-reference`。

### D4 实时配对烟测与审计禁用规范化

从仓库根目录使用授权的源码检出 `/tmp/engine` 重现：

```sh
cd verification/opal
OPAL_ENGINE_SOURCE=/tmp/engine ./tests/live-candidate-paired.sh
```

此脚本从 `Cargo.toml`/`Cargo.lock` 构建 Opal 程序，从 `$OPAL_ENGINE_SOURCE/crates/modsec/Cargo.toml` 构建候选适配器，并使用 `pkg-config` 提供的 ModSecurity 与 YAJL 编译 `reference.cpp`。脚本检查参考二进制运行时实际链接的 `libmodsecurity.so.3` 路径。可执行文件放在新建临时目录中，流程不使用受版本控制的可执行文件。四个固定夹具直接写在 `tests/live-candidate-paired.sh`：颜色/路径规则、真实无效 action、状态码加 TX 标记、阶段 1 提前 deny 加 TX 标记。完整原始比较结果保存在 `evidence/live-candidate-paired.jsonl`；D3 实际状态依次为 `different`、`inconclusive`、`different`、`different`。因此三个用例观察到差异；共同拒绝的语法用例仍为 inconclusive，因为诊断不能证明根因相同。脚本断言检查观测和传输，不断言相等。另行执行的配对 schema 烟测中 `equal` 仅覆盖选定 schema 夹具，不构成一般兼容性信用。这些作者烟测不提供安全证据或正式资格认定。

仅当规则输入完全属于保守的纯配置 allowlist，且适配器提供对应的审计禁用证据时，已接受用例的审计观测才规范化为 `disabled`。候选端条件为规则已接受、无 `audit_raw`、存在 `audit_logs` 数组及 `audit_error: "audit unavailable"`；参考端条件为规则已接受、存在 `audit_logs`、无审计错误，且诊断传输可解析为含 transaction/request/response 对象的 JSON。参考端以 `{ "byte_hex": "..." }` 表示的 `audit_raw` 只会先按十六进制解码，用于识别该诊断 JSON 传输；任意带标签的字节值仍是比较器不支持的数据。规范化相等性只替换审计观测状态（并移除候选端对应的不可用错误）；原始输入和两端完整原始结果（含完整 `byte_hex` 内容）仍保留在输出/证据中。审计消息、语义日志、干预、生命周期和探针不会被丢弃。规则不在 allowlist 内、审计错误/证据缺失或格式错误，或被比较数据中出现字节标签时，不会被提升为相等；依具体情况仍为 different 或 inconclusive。此窄范围处理仅覆盖已证实禁用审计时的诊断，不证明序列化审计行为。


## Audit comparison

格式错误或不支持的审计观测（包括 byte_hex 对象）会标记为 inconclusive，绝不会判为 equal；即使双方原始错误字节相同也如此。严格的禁用审计证明不会绕过逐事务规范化审计状态。JSON 审计 section 必须为对象，扁平记录必须包含非空 transaction_id。带标签字节路径和其他独立差异路径都会报告。诊断会指出受影响的事务索引，并保留双方完整原始适配器结果。


### 审计可比性 CLI 回归测试

在本目录运行 `cargo build --locked`，然后运行 `python3 tests/audit-comparability-cli.py target/debug/opal-diff`。该测试使用两个持久化的本地合成 worker 和四个固定输入用例，端到端测试 CLI；无需外部引擎或下载。离线构建仍要求锁定的依赖已缓存于本地 Cargo 缓存中；测试和可执行文件在运行时不会下载依赖或访问网络。
