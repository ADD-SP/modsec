# Current rule identifier

`RULE:id` is available as a literal `SecRule` variable selector. During evaluation it yields the decimal ID of the rule whose predicate is running, so a rule can compare its own ID; it is not stored in transaction state. A rule with another ID sees that other ID, rather than the preceding rule's ID, and separate transactions do not share this context. This behavior is corroborated by the project regression and a public-API v3.0.17 study credited to designer agent-1038 (evidence artifact `de85cf8e-238d-413e-ba90-aec83d70124a`): four rules with IDs 1201-1204, including a deliberate prior-ID probe, were loaded and evaluated in fresh apple/pear/apple transactions. The reference matched 1201, 1202, and 1204, but not 1203, whose `RULE:id` predicate expected the preceding ID 1202.

The reference study confirmed the target spelling `RULE:id`. It also tested the macro spelling `%{RULE:id}` and observed it expand to an empty value in message text and rule-message macro context, while logdata and setvar macro contexts had distinct results. This implementation does not implement or claim macro expansion. Other `RULE` keys, chained-rule identity semantics, enumeration/count selectors, and absent/invalid selectors are likewise unverified and out of scope.

## 当前规则标识符

`RULE:id` 可用作字面量 `SecRule` 变量选择器。求值时，它返回当前正在执行谓词的规则的十进制 ID，因此规则可以比较自身 ID；该值不会存入事务状态。不同 ID 的规则会看到自身 ID，而非前一规则的 ID；独立事务之间不共享此上下文。此行为由项目回归测试及设计者 agent-1038 基于 v3.0.17 公共 API 的研究相互印证（证据工件 `de85cf8e-238d-413e-ba90-aec83d70124a`）：加载四条 ID 为 1201–1204 的规则，在 apple/pear/apple 三个独立事务中求值；参考实现匹配 1201、1202、1204，不匹配用于探测前一规则 ID 1202 的规则 1203。

参考研究确认目标变量拼写为 `RULE:id`。研究也测试了宏写法 `%{RULE:id}`，观察到其在消息文本和规则消息宏上下文中展开为空值，而 logdata 与 setvar 宏上下文结果不同。本实现不支持或声称支持宏展开。其他 `RULE` 键、链式规则身份语义、枚举/计数选择器及缺失/无效选择器均未验证且不在范围内。
