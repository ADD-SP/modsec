# Current rule identifier

`RULE:id` is available as a literal `SecRule` variable selector. During evaluation it yields the decimal ID of the rule whose predicate is running, so a rule can compare its own ID; it is not stored in transaction state. A rule with another ID sees that other ID, and separate transactions do not share this context. Other `RULE` keys, chained-rule identity semantics, enumeration/count selectors, and macro expansion such as `%{RULE.id}` are not covered or claimed by this feature.

## 当前规则标识符

`RULE:id` 可用作字面量 `SecRule` 变量选择器。求值时，它返回当前正在执行谓词的规则的十进制 ID，因此规则可以比较自身 ID；该值不会存入事务状态。其他 ID 的规则会看到其自身 ID，独立事务之间不共享此上下文。本功能不涵盖或声称支持其他 `RULE` 键、链式规则身份语义、枚举/计数选择器，也不支持 `%{RULE.id}` 之类的宏展开。
