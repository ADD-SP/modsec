# Bare action-update metadata labels

## Scope and evidence

This increment admits an unquoted action-list field for `SecRuleUpdateActionById` through the generated statement grammar. The field remains subject to the existing action-list and action-update semantic validation; this does not add action names or change precedence.

Paired native evidence is in `verification/t1533/native-measurement.md` and `verification/t1533/native.observations.json`: original public ModSecurity v3.0.17, 96 physical configuration files, 66 accepted/30 rejected and 198 transactions across GET/POST/fresh GET. The fixtures use ordinary `SecRule REQUEST_METHOD` controls and only fruit message/tag labels. The outcome is deliberately not modeled as clean line-delimited bare operands: a single terminal bare label includes its physical LF/CRLF in the value; without a final newline it does not. A bare update followed by a declaration is rejected. Repeated bare updates are consumed as one literal operand (including intervening line breaks and subsequent directive text). Quoted controls, absent targets, declared metadata precedence, misses and fresh transactions are recorded in the paired evidence. These native observations are bounded to the fixture matrix, not a claim of full grammar compatibility.

Rust runtime regressions exercise the same fixture behaviors through `cargo test --locked -p modsec --test action_update` (31 passed on the combined PR head). In particular, the test asserts the terminal newline in bare metadata, rejection when a declaration follows, and literal-byte preservation for repeated bare metadata. The native paired matrix is the independent input/observation record; its limits are those stated in `verification/t1533/native-measurement.md` and do not establish compatibility outside those exact fixtures.

## 限定范围（中文）

本次通过生成的语句语法接纳 `SecRuleUpdateActionById` 中未加引号的动作列表字段；字段仍由既有动作列表及更新语义校验，不增加动作名称，也不改变优先级。

原版配对证据见 `verification/t1533/native-measurement.md` 与 `verification/t1533/native.observations.json`：公共 ModSecurity v3.0.17 对 96 个物理配置文件进行测量，66 个接受、30 个拒绝，并执行 198 个 GET/POST/新 GET 事务。夹具仅使用普通 `SecRule REQUEST_METHOD` 控制及 fruit 消息/标签。裸标签不是按行独立处理：单个终止裸标签会把物理 LF/CRLF 纳入值；无末尾换行时才不包含换行。裸更新后接声明会被拒绝；重复裸更新会作为一个字面操作数消费，含中间换行及后续指令文本。引号控制、不存在的目标、声明元数据优先级、未命中及新事务结果均见配对记录。结论仅限该夹具矩阵。

Rust 运行时回归使用相同普通请求变量形态；`cargo test --locked -p modsec --test action_update` 在 PR 合并基线上执行 31 项通过。测试断言裸元数据的终止换行、后续声明拒绝和重复裸标签字节保留。原版配对矩阵和局限见上述证据文件；不将有限夹具结果外推为完整兼容性结论。
