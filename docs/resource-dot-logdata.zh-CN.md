# RESOURCE 点号形式的 retained logdata

retained `logdata` 展开现在接受字面限定形式 `%{RESOURCE.member}`，作为现有 `%{RESOURCE:member}` 的别名。成员名称不区分大小写；分隔符之后的名称作为一个完整字面成员处理，不会按后续点号拆分。此别名仅用于 `RESOURCE` 家族，不扩展到其他宏家族或动态 `initcol` 行为。展开时读取事务当前选定的 RESOURCE 集合。配对符合性研究观察到，不可用或未存储的成员展开为空；这不会改变集合绑定或更新语义。

可复现证据及其限制见 [`verification/gaps/LOGDATA-RESOURCE-DOT-ALIAS-001.md`](../verification/gaps/LOGDATA-RESOURCE-DOT-ALIAS-001.md)。这些测量属于参与设计的证据，并非独立验证，也不表示 Gap 已关闭。
