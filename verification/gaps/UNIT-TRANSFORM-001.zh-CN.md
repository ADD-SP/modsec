# UNIT-TRANSFORM-001：普通 `t:urlDecode` 加号处理（T-2448）

- Rust 实现检查点：`9a6a35e5dfa60a241fa9f6b8f928bd4732f34ea3`。
- 改动：共享引擎转换 `Transformation::UrlDecode` 现将字面 `+` 转为 ASCII 空格，并保留单次 `%HH` 解码。未改动 `urlDecodeUni`。本改动不涉及事务 URI 解析器或表单解析器；它们与规则显式请求的转换属于不同输入处理路径，不据此推断其加号语义相同。
- 本地合成观测（字节长度）：`peach+apple`（11）→ `peach apple`（11）；`peach%20apple`（13）→ `peach apple`（11）；`peach apple`（11）→ `peach apple`（11）；`%2520`（5）→ `%20`（3），表明只解码一次。以上为 Rust 单元断言，不是上游测量结果。
- 此检查点已运行的回归命令/结果：`cargo test -p modsec --test phase1 --locked`（103 项通过）；对应库单元测试及 nightly 格式检查通过。`phase1` 为共享分组集成测试目标；其中现有 §2.1 GET /example、POST /example、GET /example 事务回归通过。未运行任何官方上游测试套件。
- 适用性：历史夹具 `urlDecode.json#4/#5` 记录了空格预期与字面加号输出的差异，但仅凭夹具回放不能确认未修改 v3.0.17 的实时行为。原作者侧 native/Rust 实测已另行分派；收到结果前，不得将夹具观察描述为已确认的上游行为，也不得更改官方预期。
- 范围限制：仅使用固定、无害的水果标签；无服务、表单提交、网络活动或生产 libmodsecurity 链接；未使用格式错误/对抗性输入，亦未对 `urlDecodeUni` 作结论。本修复不解决差异索引中的其他行。
