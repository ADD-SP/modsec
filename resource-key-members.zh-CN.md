# RESOURCE 键的请求成员宏

`initcol:resource=...` 和 `setrsc:...` 现在支持用点号或冒号引用 `ARGS`、
`ARGS_GET`、`ARGS_POST` 和 `REQUEST_COOKIES` 的命名成员。
宏使用当前阶段的请求快照，选择最后一个匹配值。缺失成员展开为空，选择
现有的空 RESOURCE 作用域。展开值作为字节处理，不会再次解释为宏程序。
最终键不是 UTF-8 时，返回现有的结构化集合键错误。

继续支持 TX 点号宏和命名请求头宏。其他宏族不属于本次有限实现范围；
不支持的引用仍然报错。动作参数字面量为空仍是加载错误。本次不改变
RESOURCE 键激活顺序，也不改变同一动作列表内的赋值行为。

参见[成对证据](verification/modsecurity-regression/evidence/T2884/REPORT.md)。
