# Future phase defaults and rule logging

A rule without its own `log` or `nolog` uses the default logging setting associated with its effective phase. This also applies when that phase's `SecDefaultAction` appears later in the configuration. Explicit rule-level logging flags continue to take precedence. This concerns retained rule messages; it does not change the inherited non-log actions or the rule's transformations.

For example, an explicit phase-two rule declared before phase-two `nolog` inherits that setting when evaluated in phase two. A phase-one default does not substitute for an available phase-two default.

## 中英文说明

规则未显式设置 `log` 或 `nolog` 时，使用其有效阶段对应的默认日志设置；即使该阶段的 `SecDefaultAction` 在规则之后声明，也适用此规则。规则级显式日志标志仍优先。本行为影响保留的规则消息，不改变非日志动作继承或规则转换函数。

例如，显式阶段二规则先于阶段二的 `nolog` 默认动作声明时，在阶段二执行应继承该设置。如果阶段二默认动作可用，阶段一默认动作不会取而代之。
