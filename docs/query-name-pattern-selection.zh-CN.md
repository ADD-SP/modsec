# 命名查询参数的模式选择

`SecRule ARGS_GET:/pattern/` 和 `SecRule ARGS_POST:/pattern/` 使用现有目标列表匹配器编译以斜线分隔的成员名称选择器。模式选中的候选项保留常规规则、链、日志和事务动作语义；精确名称选择器不变。

这是一个有明确边界的实现增量，不表示模式选择候选项的顺序/效果或计数变量模式已完全兼容；这些行为仍是独立的兼容性差距。请参见 `verification/gaps/ARGS-QUERY-NAME-PATTERN-001.md`，了解公开反例和证据范围。
