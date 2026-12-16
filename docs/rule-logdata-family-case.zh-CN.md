# 普通 logdata 赋值中的 RULE family 大小写

对于匹配的普通 `SecRule` 动作，`%{RULE.logdata}`、`%{RULE:logdata}` 及 ASCII 大小写变体的 `RULE` family 配合精确小写 `logdata` member，可将当前规则声明的 logdata 值投影到 TX 赋值。点号和冒号别名行为相同。member 仍区分大小写：大写或混合大小写 member，以及未知 RULE member 均展开为空；独立 `SecAction` 没有当前普通规则的 logdata，也展开为空。声明的 logdata 中缺失 TX 引用继续采用现有的 message 风格空值插值。

仅 `RULE` family 按 ASCII 忽略大小写。不将 member 大小写折叠推广到其他 family，也不改变其他宏 family、规则链或扩展。精确夹具、v3.0.17 原生观测、测试和限制见 [T1802 证据](../verification/gaps/T1802-rule-logdata-family-case.zh-CN.md)。
