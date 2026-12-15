# Static compiled rule labels

`RuleSet::rule_label` borrows metadata retained by the finalized compiler. It
reports the effective phase, raw message and log-data templates, ordered tags,
and version/revision labels. It does not expand runtime variables or sample a
clock; it is not an audit/runtime message API. Unknown identifiers and
unsupported compiled nodes are explicit lookup variants. Compilation errors
remain the typed errors returned by `Engine::load`.

## 静态编译规则标签

`RuleSet::rule_label` 借用最终编译器保留的元数据，返回有效阶段、原始消息与
日志数据模板、有序标签以及版本/修订标签。它不会展开运行时变量或读取时钟，
因此不能代替审计/运行时消息接口。未知 ID 与不支持的编译节点由明确的枚举分支
表示；编译错误仍由 `Engine::load` 以强类型错误返回。
