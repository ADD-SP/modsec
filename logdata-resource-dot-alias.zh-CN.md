# 保留 logdata 中的 RESOURCE 成员别名

保留规则 `logdata` 同时支持 `%{RESOURCE:label}` 和限定形式的点号别名 `%{RESOURCE.label}`。该别名从事务选定的 RESOURCE 集合读取字面成员 `label`。缺失或不可用的成员展开为空，与现有冒号形式一致。这不表示支持含点号的成员名或其他宏族。

## 兼容性证据

公开 v3.0.17 观察记录于 `verification/gaps/LOGDATA-RESOURCE-DOT-ALIAS-001.md`。Rust 回归测试验证两种写法及后续普通 RESOURCE 读取。本补丁尚未完成与原生实现的配对验证，不代表完全兼容。
