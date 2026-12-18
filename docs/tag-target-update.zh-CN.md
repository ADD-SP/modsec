# 按字面标签添加目标

`SecRuleUpdateTargetByTag` 会为带有完全匹配字面标签的规则添加正向目标。匹配区分大小写且要求精确相等（不是前缀匹配）。指令可位于规则声明之前或之后，并影响所有匹配规则。重复指令按声明顺序追加目标且保留重复项；原有目标仍有效。未匹配标签是有效空操作。

当前子集接受一个非空字面标签，以及 `ARGS`、`ARGS_GET` 或 `ARGS_POST` 中的一个普通正向选择器。受限的仅排除列表见[加载时目标排除](load-target-exclusions.zh-CN.md)。正则选择器、混合目标列表、其他变量族，以及目标表示不受支持的匹配规则都会明确报错。命名参数追加保留原候选项，并通过与规则身份追加相同的目标列表编译路径处理。本功能不会删除规则。

回归仅使用合成水果标签和本地 `Request` 参数。运行 `cargo test -p modsec --test target_update --locked`。v3.0.17 源码依据为 `src/rule_with_operator.cc`（`getVariablesExceptions`、`getFinalVars`）及 `src/rules_exceptions.cc`（`loadUpdateTargetByTag`）：指令保存追加项，并应用于标签匹配的规则。测试覆盖前后声明、大小写/前缀精确匹配、重复追加、匹配/不匹配规则及不支持目标；不宣称完整兼容此指令。

加载时字面集合排除列表现已部分支持；正向追加的其他边界不变。参见[加载时目标排除](load-target-exclusions.zh-CN.md)。
