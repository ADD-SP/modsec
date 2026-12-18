# 省略请求体限制动作

省略 `SecRequestBodyLimitAction` 时，读取结果为
`BodyLimitAction::Unspecified`，而不是 `Reject`。引擎为 On 时，超过
`SecRequestBodyLimit` 的请求体因此记录大小错误，但不会产生请求体限制的
403 干预。检查前缀为空（与显式 `ProcessPartial` 不同）；请求体阶段规则
仍可执行。显式 `Reject` 和 `ProcessPartial` 保持现有行为。
动作值与请求体大小限制默认值相互独立。

本次修正覆盖完整借用请求体的阶段 API。显式追加时的返回值属于独立的宿主
契约，不能从阶段结果推断。本次未新修正引擎 Off、事务局部模式变更、
处理器错误详情或请求标量投影。证据及剩余差距见
`verification/body-defaults/README.md`。
