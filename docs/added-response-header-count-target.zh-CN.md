# 添加总响应头数量目标

`SecRuleUpdateTargetById` 支持向已有的受支持简单目标添加正向 `&RESPONSE_HEADERS` 总数量目标。该目标在规则执行时求值（包括通常的响应头阶段），而非规则加载时。其值为已附加响应头条目的数量；已附加的空集合数量为零。原有目标候选仍然有效。新增数量候选按目标顺序参与规则求值和动作；重复添加不会去重。此支持不表示支持 `RESPONSE_HEADERS_COUNT` 或 `&RESPONSE_HEADERS_COUNT`，无论作为规则变量还是更新目标；这些拼写仍不受支持。直接使用 `&RESPONSE_HEADERS` 仍受支持。此限定行为不改变预加载时序、重复阶段、ByMsg 更新或通用目标策略。

回归测试：`cargo test -p modsec --locked --test count_addition_prototype`。
