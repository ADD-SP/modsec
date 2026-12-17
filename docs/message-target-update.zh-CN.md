# 按消息选择追加目标

`SecRuleUpdateTargetByMsg` 保留现有的精确、区分大小写的消息选择器及正向 `REQUEST_HEADERS` 支持。消息操作数可加引号，也可写成单个普通词元（例如 `fruit-added`）；目标操作数支持双引号或裸词元；单引号目标会被拒绝。单引号消息选择器后接裸目标仍受支持。对于匹配的普通请求变量规则，它还接受一个 `ARGS`、`ARGS_GET` 或 `ARGS_POST` 中的正向命名参数选择器。新增候选项与规则原目标共同求值，并使用相同的转换和目标编译路径。未匹配的消息仍为空操作。本次增量不涉及排除项、目标列表、规则链或其他变量族；不支持的匹配规则形式和格式错误的声明仍会产生有类型的加载错误。`SecRuleUpdateTargetById` 和 `SecRuleUpdateTargetByTag` 也支持相应的正向命名参数子集，ID 与精确字面标签的既有选择含义不变。此语法增量不代表完整兼容原生指令；实测范围与对照证据见 `verification/gaps/T2237-BYMSG-PLAIN-SELECTOR-001.md`。
