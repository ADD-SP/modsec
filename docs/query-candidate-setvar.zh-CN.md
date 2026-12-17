# 查询参数候选项的 `setvar` 效果

对于以 `ARGS` 或 `ARGS_GET` 为目标的独立 `SecRule` 条件，每个匹配的查询参数都会按候选项顺序执行一次普通标量 TX `setvar`。规则结果仍是单次 OR 归并匹配：不会重复生成消息或重复评估后续规则。后续规则和规则的 `logdata` 可观察最终 TX 值。未匹配参数不产生效果，事务状态彼此隔离。

回归目标 `cargo test -p modsec --test ordinary_macro_setvars standalone_argument_candidate_setvar::` 覆盖两个不同查询参数都匹配 `pear`、仅一个匹配和均不匹配的控制用例、后续选择器与日志数据、两种支持的选择器及新事务。本范围不声明链式规则或其他无关动作语义。
