# 否定式模式选择 TX 变量的匹配元数据

模式选择的 TX 文本比较通过否定条件成功时，如果没有候选项满足原始的正向操作符，则所选候选项仍作为 `%{MATCHED_VAR}` 和 `%{MATCHED_VAR_NAME}` 的匹配上下文。若存在正向匹配候选项，则保持现有上下文优先级。选择器候选顺序和规则聚合匹配结果均不变。

回归测试位于 `crates/modsec/tests/labels/tx_regex_numeric.rs`；范围限定的证据记录位于 `verification/gaps/TX-SELECTED-NEGATED-MATCH-METADATA-001.md`。
