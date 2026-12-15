# RESOURCE 绑定与赋值顺序

RESOURCE `initcol` 绑定会在动作列表处理完成后提交。因此，同一 `SecAction` 中的 RESOURCE `setvar` 不会写入这个尚待提交的集合，后续字面量选择器也读不到该成员。这一有限行为与实测的 ModSecurity v3.0.17 夹具一致。绑定完成后的后续动作可以赋值；共享集合存储中的该成员可在后续事务中被字面量 RESOURCE 选择器读取。

这不表示所有未绑定赋值都会被忽略：没有待提交或已提交绑定时，赋值仍会报错。普通保留的 `logdata` 现在可通过事务所选键展开已绑定的字面量标量 `RESOURCE:member`；缺失成员展开为空。动态成员和动作顺序变体仍不在已验证范围内。原始同动作夹具仍为空，因为待提交绑定在该动作列表中不可读。详见 [T1091 差距证据](../verification/gaps/T1091-resource-same-action.md)。
