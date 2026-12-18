# 加载时目标排除（部分支持）

SecRuleUpdateTargetById 可在规则声明前后添加受支持的正向目标或排除项。该指令提供的集合正则排除项按候选项的**名称跨已编译的集合族**匹配，默认不区分大小写；模式内选项仍生效。例如，!ARGS:/^apple/ 也会过滤名为 apple 的 ARGS_NAMES 候选项。直接写在规则上的普通排除项仍保持既有的集合族内语义。本次增量不为旧式标量目标、计数、自定义提供器或规则链实现跨族过滤。

SecRuleUpdateTargetByTag 和 SecRuleUpdateTargetByMsg 另支持仅含排除项的列表，适用集合为 ARGS、ARGS_GET、ARGS_POST、REQUEST_HEADERS、RESPONSE_HEADERS 和 REQUEST_COOKIES。支持整个集合及字面名称排除。元数据选择保持精确且区分大小写；有效但未匹配的选择器为空操作。排除项过滤最终候选并集，包括其他身份指令追加的正向目标。标签追加目标保留已编译的排除项。原有标量目标及其他规则仍生效，不会删除规则或事务。

~~~apache
SecRuleEngine On
SecRule ARGS "@streq red" "id:281601,phase:1,pass,log,tag:orchard"
SecRuleUpdateTargetByTag "orchard" "!ARGS:apple"
~~~

元数据指令仍拒绝正则排除、正向与排除混合列表、计数、不支持的集合族、规则链及不支持的匹配规则表示。原有正向追加子集及解析边界不变。格式错误返回加载错误；即使没有规则匹配元数据，不支持的目标仍返回错误。

原始输入、证据、限制和永久回归命令见 verification/gaps/LOAD-TARGET-EXCLUSION-001.md。这不表示完整兼容指令，也不代表差距已独立复验关闭。
