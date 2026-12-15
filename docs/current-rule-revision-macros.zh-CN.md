# logdata 中的当前规则修订号宏

在保留的 `logdata` 中，实测原生 v3.0.17 的 `%{RULE:rev}` 和 `%{RULE.rev}` 均展开为空字节，无论匹配规则是否声明修订号。此观察仅适用于保留 logdata 中的这些选择器；不代表标量目标或 `setvar` 行为。其他大小写形式不作别名主张。永久复现和范围说明见 `verification/gaps/T908-current-rule-revision-logdata.md`。
