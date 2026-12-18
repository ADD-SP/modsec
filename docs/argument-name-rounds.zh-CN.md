# 参数名称的 multiMatch 轮次

`ARGS_NAMES`、`ARGS_GET_NAMES` 和 `ARGS_POST_NAMES` 在 `multiMatch` 下对原始
物理名称以及每次相邻变化后的转换结果求值。转换未改变当前字节时，不产生额外的
操作符、动作或日志轮次。经过变化后再次回到较早的字节仍是新轮次。不同物理参数
中的相同名称仍分别处理。

例如，`aster` 配合 `t:none,t:lowercase,t:uppercase,t:lowercase` 产生三个轮次：
`aster`、`ASTER`、`aster`，而不是四个。成功轮次的 TX 动作及宿主日志投递保留
各自的进度，不会重复计算未改变内容的 lowercase 结果。普通非 multiMatch 求值不变。

专用回归对照原版 v3.0.17 快照，检查全部五个阶段的回调和保留记录，以及规则集
复用。命令和边界见 `verification/argument-name-rounds/REPORT.md`。本变更不声称
修复参数值或 JSON 的投递、独立计数、普通选定查询/请求体顺序，也不声称完全兼容
规则链、联合选择器或目标更新。
