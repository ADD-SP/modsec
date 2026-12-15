# 按标签静态更新目标

生成式解析器识别一条 `SecRuleUpdateTargetByTag` 语句，其中包含非空静态标签字面量和一个普通附加目标。支持单引号或双引号操作数及常见空白形式。解析成功不代表可执行：当前公开引擎加载器对此指令返回类型化的 `LoadErrorKind::Unsupported`，不会静默接受无效操作。编译执行和标签匹配不在本次范围内。现有 `SecRuleUpdateTargetById` 行为保持不变。
