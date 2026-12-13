# East 观测比较器

此工具仅使用标准库、离线比较成对记录；它不运行任一引擎，也不负责适配引擎专属输出。适配器作者须按以下版本化契约映射观测，且不得丢弃源证据。输入为 UTF-8 JSON Lines，每行一个独立用例。运行 `python3 tools/verification/east/compare.py observations.jsonl`；输出为 JSON Lines。

## 输入契约（schema version 1）

每个用例是包含 `schema_version: 1`、非空稳定 `case_id`、`identity` 对象以及 `sides.reference` 和 `sides.candidate` 的对象。`identity` 须包含非空字符串标识 `rules`、`configuration`、`initial_state` 和 `inputs`，分别标识双方使用的确切规则、有效配置、初始持久状态及有序事务输入（例如稳定内容摘要）。在给出任何判定前都必须提供此共享身份；适配器须先核实身份一致再构造配对记录。`case_id` 标识配对用例，而非任一引擎运行。每侧包含 `load` 和有序的 `transactions` 数组。`load.accepted` 为布尔值。加载被拒绝时，双方还须提供规范化的分类 `rejection_reason` 和描述配置应用情况的 `load_effect`；不要比较错误文本。每个事务包含 `transaction_id`、`observations` 和 `effects`。`observations` 是适配器整理的宿主可见生命周期结果、变量/集合、匹配/捕获、干预及相关日志事实。`effects` 是有序的宿主可见动作效果数组。须保留事务顺序以及观测中跨事务延续的状态。使用 JSON 标量/对象/数组及稳定的语义标识；避免引擎私有细节。

比较器严格比较映射值及数组顺序。它不推断等价性、不规范化时间戳，也不忽略易变字段：适配器须在映射字段中保留原始记录，并提供一致规范化后的语义值。未映射的引擎原生证据可放在可选用例元数据中，不能取代映射数据。输出在 `raw` 中包含完整原始解析记录（无效 JSON 行则在 `raw_line` 中原样保留）。缺失或格式错误的必需数据会得到 `inconclusive`，绝不会算通过。事务序列须为对象数组；事务 ID 须为非空字符串，observations 须为对象，effects 须为数组。拒绝原因须为非空字符串，加载效果须为非空 JSON 值。格式无效优先于差异结论。结论为 `compatible`、`different` 或 `inconclusive`；差异包含稳定路径和原因码。`compatible` 仅表示所提供观测之间兼容，不代表证明引擎整体兼容。

## 测试

运行 `python3 -m unittest discover -s tools/verification/east -p 'test_*.py'`。
