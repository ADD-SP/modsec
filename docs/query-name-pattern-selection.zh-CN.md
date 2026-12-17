# 命名查询参数的模式选择

`SecRule ARGS_GET:/pattern/` 和 `SecRule ARGS_POST:/pattern/` 使用现有目标列表匹配器编译以斜线分隔的成员名称选择器。模式选中的候选项保留常规规则、链、日志和事务动作语义；精确名称选择器不变。

这是一个有明确边界的实现增量，不表示模式选择候选项的顺序/效果或计数变量模式已完全兼容；这些行为仍是独立的兼容性差距。请参见 `verification/gaps/ARGS-QUERY-NAME-PATTERN-001.md`，了解公开反例和证据范围。

参与设计者针对本 PR head（`5879c2f8ca2e61809d302b0f17fd75a429235ee9`）进行的源代码构建配对测量保存在 `verification/gaps/ARGS-QUERY-NAME-PATTERN-001/evidence/exact-5879c2f8/`。该测量报告有序投影一致数从 17/28 提高到 24/28；公开的正向链和简单规则效果现已一致，已知残余仍未解决。这是作者团队证据，不是独立验证。
