# SecRuleUpdateTargetByMsg 与查询参数名称模式

普通非链式 `ARGS_GET` 规则使用斜杠分隔的名称选择器时，`SecRuleUpdateTargetByMsg` 添加精确目标后，原选择器和新增选择器都必须保留。编译器保留原有编译选择器，并按规则目标位置追加新增选择器。永久回归分别在新事务中覆盖仅原目标、仅新增目标、两者同时存在及两者均不存在。

兼容性证据和范围限制见 [T2193-BYMSG-PATTERN-ORIGINAL-001](../verification/gaps/T2193-BYMSG-PATTERN-ORIGINAL-001.md)。native/Rust 修复前材料位于 `verification/evidence/T2202-BYMSG-PATTERN-ORIGINAL-001/before/`；参与设计者对 `ffab478` 与集成提交 `242a53a` 的修复后报告及配对原始输出位于 `verification/evidence/T2202-BYMSG-PATTERN-ORIGINAL-001/after-ffab478/` 和 `after-242a53a/`。本任务范围内的目标添加对照在两个测量版本上均一致，但另有尚未解决的原始模式元数据差异，见 [T2202-BYMSG-PATTERN-METADATA-001](../verification/gaps/T2202-BYMSG-PATTERN-METADATA-001.md)。本文不宣称目标更新功能普遍兼容。
