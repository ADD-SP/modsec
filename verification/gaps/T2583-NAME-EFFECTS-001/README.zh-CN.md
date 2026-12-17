# T2583-NAME-EFFECTS-001

类别：语义差异。状态：已确认，修复及独立复验待完成。
发现版本 `6f1947a3ec676ded002a7b545d4b1eef00edd3e7`，公开 #1234
评论 #7822179297（T-2578）；当前基线
`e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9`。其间 #1096 未解决此缩减例。
任务 T-2583。

父记录 `../T2562-NAME-PATTERN-001/` 保留原始选择能力验收、原始输出、
计数/上下文/捕获协调和限制。公开独立报告在集成版本上确认选择、计数、
上下文、捕获及消息顺序：504 个事务、18 种配置中 462 条完整流一致，
42 条仅后续 TX 增量读取不同，另有 108 个缩减/对照事务。
这是既有证据来源，不是本次重跑或完整引擎验收；本记录不关闭父记录。

本次在当前基线重新执行 reduction.conf：GET
`/orchard?orch_plum=11&orch_plum=22`，原版后续日志数据为 2，Rust TX.seen 为 1。
原版运行时为未修改的已安装 3.0.17，来源/版本既有验证见上述公开评论。
未读取旧工件或历史归档。reduction-native.txt 为新原版输出，
reduction-baseline-rust.txt 保留原始 Rust 观察。

cases.tsv 与 rules.conf 包含 54 种普通配置，每种复用规则集处理第二个空事务：
组合/POST/GET 名称模式、字面和裸集合对照、查询、启用的 URL 编码表单、
纯文本 multipart、重复/不同/交错/反序名称、单值/缺失和跨来源分组。
双方加载及阶段调用成功。baseline-rust.txt 保留修复前顺序观察。
原版对首次出现的同名组逐项执行 TX 赋值，Rust 对组合/POST 模式只执行一次。
捕获及单数消息上下文另行保留，不要求内部遍历相同。

原版命令：`python3 verification/gaps/T2583-NAME-EFFECTS-001/reproduce.py`。
Rust 命令：`cargo test --locked -p modsec --test request_count arguments::name_pattern_effects:: -- --nocapture`。
永久回归不排序地比较事件，核对观察者与保留消息、宿主 TX 读取、后续阶段和事务隔离。
规范化仅选取用例编号及完整规则事件；原版版本/加载/阶段结果另行保存。
最初空事务仍用 multipart 类型，Rust 拒绝无效空体；测量前双方均改为空 URL 编码表单。
这是夹具修正，不是引擎兼容性结论。

范围仅限离线合成普通功能、安全公开接口；不含检测器/安全测试、插桩、文件部分、
官方套件、链、multiMatch、目标更新、一般模式等价、错误模式接受、审计输出或穷举。
无依赖或直接 unsafe 变更。保留 TX 值可间接到达既有不透明消费者，已通知 Driver
安排当前版本独立 §6.4 评估，普通功能证据不替代它。构建/测试/格式/Clippy 分别在 PR 记录。
