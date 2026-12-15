# Local civil-time rule variables

`TIME_HOUR`, `TIME_MIN`, and `TIME_SEC` are native scalar rule targets. Each is resolved when a rule evaluates and is formatted as exactly two ASCII decimal digits: hour `00`–`23`, minute and second `00`–`59`. They may be used in ordinary `SecRule` targets; keyed forms such as `TIME_MIN:foo` and `TIME_SEC:foo` are invalid. Resolution uses the system local timezone through `tz-rs`. Clock and timezone failures remain typed variable-resolution errors rather than being treated as absent values.

`TIME_EPOCH` remains the independent Unix-seconds scalar. These local civil-time variables do not change `TIME_HOUR` or epoch semantics.

`TIME_YEAR` is the decimal local year (no assumed fixed width), `TIME_MON` is the unpadded month `1`–`12`, `TIME_DAY` is the zero-padded day `01`–`31`, and `TIME_WDAY` is the ISO weekday `1` (Monday)–`7` (Sunday). They are scalar ordinary targets and do not accept keyed forms. This bounded subset does not implement other date/time selectors or macros.

## 中文

`TIME_HOUR`、`TIME_MIN` 和 `TIME_SEC` 是原生标量规则目标，在规则求值时解析，并固定格式化为两个 ASCII 十进制数字：小时为 `00`–`23`，分钟和秒为 `00`–`59`。它们可用于普通 `SecRule` 目标；带键形式（例如 `TIME_MIN:foo` 和 `TIME_SEC:foo`）无效。解析通过 `tz-rs` 使用系统本地时区。时钟或时区故障会保留为有类型的变量解析错误，不会被视为变量缺失。

`TIME_EPOCH` 仍是独立的 Unix 秒数标量。这些本地民用时间变量不会改变 `TIME_HOUR` 或 epoch 的语义。

`TIME_YEAR` 是十进制本地年份（不假设固定宽度）；`TIME_MON` 是不补零的月份 `1`–`12`；`TIME_DAY` 是补零的日期 `01`–`31`；`TIME_WDAY` 是 ISO 星期 `1`（星期一）至 `7`（星期日）。它们是普通标量目标，不接受带键形式。本实现子集不支持其他日期/时间变量或宏。
