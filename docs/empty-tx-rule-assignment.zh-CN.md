# 规则赋值中的空 TX 成员

规则动作中的普通字面量空 TX 成员（例如 `setvar:TX.=apple`）会被接受为规则级
空操作：执行继续，但该动作不会创建空名称 TX 条目，也不会把 `apple` 赋给其他成员。
此行为与宿主状态访问区分开来。公开 Rust 事务状态 API 仍使用强类型
`InvalidName` 错误拒绝空名称。

本兼容性说明仅涵盖与 ModSecurity v3.0.17 对照测量的字面量赋值，不规定动态展开的名称、
其他集合或其他赋值形式。证据、夹具及限制见
[`verification/gaps/T-1698-empty-tx-member/README.md`](../verification/gaps/T-1698-empty-tx-member/README.md)。
