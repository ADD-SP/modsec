# UNIT-TRANSFORM-001：普通 `t:urlDecode` 加号处理（T-2448）

- 仓库权威参考：未修改的上游夹具 `transformations:transformations/urlDecode.json#4`（`Test Case`）和 `#5`（`%+`）均预期输出空格。适配器与夹具的观测记录于上述源结果 SHA 对应的 `verification/unit-replay/results/transformations.jsonl`。夹具是公开 gap 的参考，并非运行时行为的独立证明；下文配对的 v3.0.17 实时运行报告提供该证据。未修改夹具或预期。
- Rust 实现检查点：`9a6a35e5dfa60a241fa9f6b8f928bd4732f34ea3`。
- 改动：共享引擎转换 `Transformation::UrlDecode` 现将字面 `+` 转为 ASCII 空格，并保留单次 `%HH` 解码。未改动 `urlDecodeUni`。本改动不涉及事务 URI 解析器或表单解析器；它们与规则显式请求的转换属于不同输入处理路径，不据此推断其加号语义相同。
- 本地合成观测（字节长度）：`peach+apple`（11）→ `peach apple`（11）；`peach%20apple`（13）→ `peach apple`（11）；`peach apple`（11）→ `peach apple`（11）；`%2520`（5）→ `%20`（3），表明只解码一次。以上为 Rust 单元断言，不是上游测量结果。
- 此检查点已运行的回归命令/结果：`cargo test -p modsec --test phase1 --locked`（103 项通过）；对应库单元测试及 nightly 格式检查通过。`phase1` 为共享分组集成测试目标；其中现有 §2.1 GET /example、POST /example、GET /example 事务回归通过。未运行任何官方上游测试套件。
- 适用性：历史夹具 `urlDecode.json#4/#5` 记录了空格预期与字面加号输出的差异，但仅凭夹具回放不能确认未修改 v3.0.17 的实时行为。参与实现的作者使用未修改 v3.0.17 运行时，对精确 Rust 源检查点 `9a6a35e5dfa60a241fa9f6b8f928bd4732f34ea3` 进行了 native/Rust 对照：改动后六个无害字面用例的直接组件输出和保留的 `MATCHED_VAR` 均一致（6/6；改动前为 5/6）。`peach+apple` 现均为 `peach apple`；`%2B` 两端仍保留字面加号（单次解码）；普通空格、`%20`、`%70each%20apple` 和否定对照 `apple` 均一致。这支持普通 `t:urlDecode` 差异的适用性，但属于作者侧证据而非独立验证，不修改夹具预期，也不关闭其他差异。
- 配对报告 artifact：`4eaf2950-2c0d-48d0-a31f-5558940496b5`（SHA-256 `33386d10c07b4f7c14502637b0c74e79ebd5b9101f55c0ad0790c400e2b500a2`），含源码/运行时身份、输入、原始及规范化观测、命令和范围限制。改动前 artifact：`3b625358-c855-4b64-a365-5da6d8411edc`。
- 范围限制：仅使用固定、无害的水果标签；无服务、表单提交、网络活动或生产 libmodsecurity 链接；未使用格式错误/对抗性输入，亦未对 `urlDecodeUni` 作结论。本修复不解决差异索引中的其他行。

### 当前主线维护说明（T-2448）

在已集成的当前主线版本中，转换后候选值到达检测器时，Rust/C 边界仅借用输入切片。项目 C bridge 自行持有 SQLi 的 9 字节指纹临时缓冲区，同步返回标量，不保留 Rust 指针或句柄。固定 v4.0.3 的源码/构建身份及调用者本地存储假设记录于 `crates/modsec/detector_abi.c`、`crates/modsec/src/detector.rs` 和 `crates/modsec/vendor/libinjection/ORIGIN.md`；`build.rs` 输出实际选定的 C 编译器参数，并编译所列固定翻译单元。该维护边界不改变 `t:urlDecode` 结果、URI 解析、表单解析或 `urlDecodeUni`，也不声称上游提供普遍生命周期/并发保证或已穷尽 §6.4 审查。受影响对象及限制仍须由独立 Safety 复核。当前提交 `49be283480943013451f25d66e01f477899124c4` 上，`cargo test --workspace --locked` 通过，包括分组集成目标 `phase1` 的 110 项及明确的 §2.1 GET/POST/GET 用例；未运行官方测试套件。
