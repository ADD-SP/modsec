# GLOBAL macros in retained messages

Retained rule `msg` and `logdata` may expand ordinary scalar `%{GLOBAL.name}` references against the transaction's selected GLOBAL collection. Missing members expand to empty. The GLOBAL value remains shared across transactions using the bound collection; TX values remain transaction-local. This is limited to ordinary member reads and does not imply support for other namespaces or macro contexts.

The synthetic v3.0.17 comparison and regression scope are recorded in [`verification/gaps/GLOBAL-MESSAGE-001.md`](../verification/gaps/GLOBAL-MESSAGE-001.md).

## 保留消息中的 GLOBAL 宏

保留的规则 `msg` 和 `logdata` 可将普通标量 `%{GLOBAL.name}` 引用展开为事务所选 GLOBAL 集合中的值。缺失成员展开为空。绑定集合中的 GLOBAL 值可由后续事务读取；TX 值仍仅属于当前事务。此范围仅限普通成员读取，不代表支持其他命名空间或宏上下文。

合成 v3.0.17 对照及回归范围记录于 [`verification/gaps/GLOBAL-MESSAGE-001.md`](../verification/gaps/GLOBAL-MESSAGE-001.md)。
