# 按消息选择追加目标

`SecRuleUpdateTargetByMsg` 保留精确、区分大小写的消息选择器及正向 `REQUEST_HEADERS` 支持。消息操作数可加引号，也可写成单个普通词元；目标操作数支持双引号或裸词元，单引号目标会被拒绝。单引号消息选择器后接裸目标仍受支持。对于受支持的标量 `TX:name` 规则和普通请求变量规则，它接受一个正向字面 `REQUEST_HEADERS:name` 追加目标；对于受支持的规则，也接受 `ARGS`、`ARGS_GET` 或 `ARGS_POST` 中的单个正向命名参数选择器。新增候选项与原目标共同求值，不会替换原目标。请求阶段的头字段标签比较不区分大小写。未匹配的消息仍为空操作。受限的仅排除列表见[加载时目标排除](load-target-exclusions.zh-CN.md)。正向追加增量仍不涉及混合目标列表、规则链或其他变量族；不支持的匹配规则形式和格式错误声明仍产生有类型的加载错误。`SecRuleUpdateTargetById` 和 `SecRuleUpdateTargetByTag` 也支持相应的正向命名参数子集；ID 与精确字面标签选择含义不变。此语法增量不代表完整兼容原生指令；实测范围及对照证据见 `verification/gaps/T2237-BYMSG-PLAIN-SELECTOR-001.md`。

加载时字面集合排除列表现已部分支持；正向追加的其他边界不变。参见[加载时目标排除](load-target-exclusions.zh-CN.md)。
