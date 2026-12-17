# 普通混合查询与方法变量效果

对于非链式、非 `multiMatch` 规则，当目标同时包含一个字面名称选择器 `ARGS_GET:<name>` 和 `REQUEST_METHOD` 时，按候选顺序应用成功候选的效果。依赖捕获值的 TX 赋值在展开 RHS 前使用当前成功候选的捕获。普通规则仅保留一条消息；未匹配候选不写入 TX。其他选择器族、目标更新语义、规则链及 `multiMatch` 行为不变。

参阅[英文说明](query-ordinary-mixed-effects.md)及差异记录 [`verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md`](verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md)。
