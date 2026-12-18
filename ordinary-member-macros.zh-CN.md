# 普通具名成员宏

在保留的 `logdata` 和普通 TX `setvar` 值中，`ARGS:resource` 与
`ARGS.resource` 选择忽略 ASCII 大小写后最后出现的匹配参数。
`REQUEST_COOKIES:orchard` 与 `REQUEST_COOKIES.orchard` 同样选择最后匹配的
cookie，包括最后值明确为空的情况。缺失成员展开为空。规则目标的集合枚举不变。

`RULE.msg` 依赖上下文：在保留的 logdata 中展开为空，而在普通规则 TX 赋值中
复制声明的消息。保留这项既有行为，不用通用元数据回退替代。不相关的未知宏族和
格式错误的引用仍返回强类型错误。

作者在本地 v3.0.17 上的观测、完整输入、命令和限制见
`verification/ordinary-member-macros/REPORT.md`。这仅是限定范围的兼容性修复，
不代表完整 cookie、解析器、日志行为一致，也不代表独立复验或 Gap 关闭。
