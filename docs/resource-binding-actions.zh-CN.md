# RESOURCE 绑定与赋值顺序

RESOURCE `initcol` 绑定会在动作列表处理完成后提交。因此，同一 `SecAction` 中的 RESOURCE `setvar` 不会写入这个尚待提交的集合，后续字面量选择器也读不到该成员。这一有限行为与实测的 ModSecurity v3.0.17 夹具一致。绑定完成后的后续动作可以赋值；共享集合存储中的该成员可在后续事务中被字面量 RESOURCE 选择器读取。

这不表示所有未绑定赋值都会被忽略：没有待提交或已提交绑定时，赋值仍会报错。普通保留的 `logdata` 现在可通过事务所选键展开已绑定的字面量标量 `RESOURCE:member`；缺失成员展开为空。动态成员和动作顺序变体仍不在已验证范围内。原始同动作夹具仍为空，因为待提交绑定在该动作列表中不可读。详见 [T1091 差距证据](../verification/gaps/T1091-resource-same-action.md)。

`&RESOURCE:literal-member "@eq 0"` 和 `@eq 1` 统计成员是否存在于事务当前绑定的集合，而不是值的字节数。因此已存在的空值计为一个；缺失成员或未绑定集合的事务计为零。覆盖写入不改变计数。成员清除不属于本功能：当前 Rust 对 `setvar:!resource.member` 返回有类型的状态错误，因此不宣称或改变清除语义。选择器仍限于现有字面成员语法，不是整个集合计数，也不扩展动态选择器。Rust 回归覆盖存在/空值、覆盖写入、不同绑定及 phase 2 读取。原版 v3.0.17 接受并执行公开 #1007 示例 `&RESOURCE:label "@eq 0"`，修复前 Rust 则以不支持项拒绝。持久证据仅记录该实测案例；其他组合是 Rust 回归测试，并未声称原版兼容性已测。详见 [RESOURCE 成员计数记录](../verification/gaps/RESOURCE-LITERAL-MEMBER-COUNT-001.md)。
