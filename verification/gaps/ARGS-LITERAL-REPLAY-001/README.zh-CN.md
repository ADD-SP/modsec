# 普通组合查询字面键的 TX 重放

范围：离线、全新内存 GET 事务，无害园艺标签，合法 Host 请求头，普通正向第一阶段 `@contains pea`、`t:none`、pass/log。不涉及安全场景、流量、检测器测试、插桩或修改后的官方实现。每个目标加载同一规则一次，复用于十个独立事务。

基线为 ef0004b1564320407327178b85692397eb3a2b65。`rust.before.out` 是本次通过公开 API 新建客户端取得的结果，不复用 T-2606 证据。官方为未修改的 ModSecurity v3.0.17 (Linux)，pkg-config 3.0.17；发布包 SHA-256 为 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50。Rust 1.100.1、Cargo 1.100.1，nightly rustfmt 1.12.0-nightly。依赖锁定，继承 Cargo 配置，无新增或升级依赖。

完整命令见英文版 Commands；`rules.template`、`targets.txt`、`cases.tsv`、C++ 客户端和 Rust 示例保留全部输入。官方回调消费默认服务器日志，直接输出公开保留的 RuleMessage 数据；安装回调后复跑结果逐字节相同。比较器仅去除官方版本首行，不规范化消息数据。Rust 客户端断言类型化 `Continue`，显示成官方成功标记 `api=1,1`。两端成功加载；官方加载失败则终止客户端。不发送网络请求。

40 组对照中，修复后 20 个字面键用例一致，其中修复了 4 个组合键差异。`fruit=pear&fruit=peach` 官方 TX 轨迹为 `|peach|pear`，原 Rust 为 `|pear|peach`；两端同规则单值上下文均为 `ARGS:fruit=pear`，修复未改变它。相邻赋值读取本候选更新后的轨迹，后续 TX 规则读取一致。保留倒序、相同重复值、交错、不匹配项、单值、未命中、空值和缺失对照。

20 个模式对照修复前后逐字节不变；其中 12 个存在原有差异，未宣称修复或兼容。组合模式在 Rust 中未选出值（6 个正例），官方按物理顺序选值；仅查询模式的 TX 副作用一致，但 Rust 单值名称/值不一致（6 个正例）。分别登记 ARGS-PATTERN-SELECTION-001、ARGS-GET-PATTERN-CONTEXT-001。

根因：字面 ARGS 已进入普通逐候选 TX 调度，但调度仍按物理正序。补丁仅对无目标更新的正向独立、第一阶段、仅查询的字面 ARGS 反转调度索引，不修改匹配记录、单值上下文、查询来源、引用或捕获。官方 `variable.h` 的字面键分支调用 `AnchoredSetVariable::resolve` 的 `equal_range`，不同于整体集合或模式遍历；不据此宣称所有哈希布局均已证明兼容。

不改变或宣称覆盖裸 ARGS（T-2606/#1254）、裸 ARGS_GET（T-2608）、链、multiMatch、否定、目标更新、表单/第二阶段、其他操作符或全面兼容。既有表单模式回归仍需定向运行。原始结果属开发证据，精确 head 的构建/测试/格式/lint 单独记于 PR。差异关闭仍待独立集成复验。
