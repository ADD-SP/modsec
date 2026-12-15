# Local civil-time rule variables

`TIME_HOUR`, `TIME_MIN`, and `TIME_SEC` are native scalar rule targets. Each is resolved when a rule evaluates and is formatted as exactly two ASCII decimal digits: hour `00`–`23`, minute and second `00`–`59`. They may be used in ordinary `SecRule` targets; keyed forms such as `TIME_MIN:foo` and `TIME_SEC:foo` are invalid. Resolution uses the system local timezone through `tz-rs`. Clock and timezone failures remain typed variable-resolution errors rather than being treated as absent values.

`TIME_EPOCH` remains the independent Unix-seconds scalar. These local civil-time variables do not change `TIME_HOUR` or epoch semantics.

## 中文

`TIME_HOUR`、`TIME_MIN` 和 `TIME_SEC` 是原生标量规则目标，在规则求值时解析，并固定格式化为两个 ASCII 十进制数字：小时为 `00`–`23`，分钟和秒为 `00`–`59`。它们可用于普通 `SecRule` 目标；带键形式（例如 `TIME_MIN:foo` 和 `TIME_SEC:foo`）无效。解析通过 `tz-rs` 使用系统本地时区。时钟或时区故障会保留为有类型的变量解析错误，不会被视为变量缺失。

`TIME_EPOCH` 仍是独立的 Unix 秒数标量。这些本地民用时间变量不会改变 `TIME_HOUR` 或 epoch 的语义。
