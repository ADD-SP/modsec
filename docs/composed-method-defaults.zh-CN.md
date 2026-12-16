# 组合方法规则默认转换

`Engine::load_method_sources_composed` 是新增的不可变编译入口，适用于受限的普通方法及命名 `ARGS_GET` 文本规则子集。每个 `ConfigSource` 单元最多接受一个受支持的 phase-1 默认声明；声明必须是 `pass,log`，且只含 `t:lowercase`、`t:uppercase`、`t:trim` 和/或 `t:hexEncode`。默认转换向量按输入单元顺序连接并按顺序保留重复项；声明前后的规则均使用组合默认值。首个 phase-1 默认声明之前的普通规则可以省略本地 phase 和 pass/log 动作；编译时由该实际存在的有效默认声明补充。此行为仅限受支持的 phase-1 默认动作，不是通用动作回退。既有 `load`、`load_sources` 和 `load_method_sources` 的重复声明行为保持不变。该入口不扩大指令支持范围，并对无效单元返回带来源标签的错误。

显式规则转换仍遵循正常语义：`t:none` 清除继承转换，之后应用规则自身转换。组合结果保留规则顺序及来源，是不可变且可重复使用的 `RuleSet`。
