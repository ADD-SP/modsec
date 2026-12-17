# 条件规则 `skip:0` 行为

引擎在条件 `SecRule` 和独立 `SecAction` 上均接受 `skip:0`。零计数为空操作：后续规则仍可执行。正计数保留正常的有序规则序列语义，包括事务内跨阶段延续。缺失、非数字、带符号、小数及超出范围的值仍会导致加载错误。`verification/T1892/conditional_zero.conf` 是使用无害水果标签的回归夹具；Rust 与原生实现的配对重放使用同一文件及公开 API。历史对照和后续复现是分开的观测；参见 `verification/T1892/README.md` 与 `historical-counterexample.md`。

这是有限范围的兼容性结果，不代表覆盖所有 skip 形式、规则链或规则行为。
