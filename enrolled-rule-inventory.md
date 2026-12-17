# Retained rule inventory

`RuleSet::enrolled_rules()` exposes a borrowed, read-only view of compiler-retained top-level SecRule groups and SecAction declarations. It reflects successful load-time removal, not runtime execution. Marker directives and chain continuation members are not separate entries; chain membership is represented on the group. The initial view omits other enrollment classes and does not provide source-receipt occurrence joins. Existing `rule_origin` remains the API for available file-origin metadata; in-memory sources do not receive invented paths.

## 保留规则清单

`RuleSet::enrolled_rules()` 提供编译器最终保留的顶层 SecRule 组及 SecAction 声明的只读借用视图，体现加载时移除后的结果，而非运行时执行情况。标记指令和链续接成员不会作为独立条目出现；链信息记录在规则组上。当前视图不覆盖其他登记类别，也不提供源读取回执的出现次数关联。已有 `rule_origin` 仍用于可获得的文件来源信息；内存来源不会被虚构为文件路径。


## RESOURCE member arithmetic / RESOURCE 成员算术

Bound literal RESOURCE members support checked relative integer updates through `+N` and `-N`; plain assignment and expansion retain their prior text semantics. Evidence and scope are recorded in `verification/T2060-resource-arithmetic/`.

已绑定的字面 RESOURCE 成员支持通过 `+N` 和 `-N` 进行检查式整数更新；普通赋值及宏展开保留原有文本语义。证据和范围记录于 `verification/T2060-resource-arithmetic/`。
