# Local civil-time rule variables

`TIME` is a native scalar rule target resolved as one local civil-time sample formatted `HH:MM:SS` (24-hour clock, ASCII digits). Without `TZ` it uses the system local timezone. On Unix, a named `TZ` identifier is read only beneath `/usr/share/zoneinfo` and parsed by `tz-rs`; POSIX TZ strings are parsed directly. `TZDIR` is intentionally ignored, absolute paths and traversal are not read, and this is not a general libc TZ implementation. Keyed forms such as `TIME:foo` are invalid. Clock and timezone failures remain typed variable-resolution errors rather than being treated as absent values. `TIME_HOUR`, `TIME_MIN`, and `TIME_SEC` are also native scalar rule targets, each formatted as exactly two ASCII decimal digits.

`TIME_EPOCH` remains the independent Unix-seconds scalar. These local civil-time variables do not change `TIME_HOUR` or epoch semantics.

`TIME` civil components, including `TIME_YEAR`, `TIME_MON`, `TIME_DAY`, and `TIME_WDAY`, use the same local-zone projection and therefore honor ordinary named Unix `TZ` values. No environment mutation is performed by the library; applications should set the environment before starting the process/threads.

`TIME_YEAR` is the decimal local year (no assumed fixed width), `TIME_MON` is the unpadded month `1`–`12`, `TIME_DAY` is the zero-padded day `01`–`31`, and `TIME_WDAY` is the ISO weekday `1` (Monday)–`7` (Sunday). They are scalar ordinary targets and do not accept keyed forms. This bounded subset does not implement other date/time selectors or macros.

## 中文

`TIME` 是原生标量规则目标，解析为单次本地民用时间读数并格式化为 `HH:MM:SS`（24 小时制、ASCII 数字）。未设置 `TZ` 时使用系统本地时区。在 Unix 上，命名 `TZ` 标识符仅从 `/usr/share/zoneinfo` 下读取并由 `tz-rs` 解析；POSIX TZ 字符串直接解析。此实现忽略 `TZDIR`，不读取绝对路径或路径遍历，并非通用 libc TZ 实现。带键形式（如 `TIME:foo`）无效。时钟或时区故障会保留为有类型的变量解析错误，不会被视为变量缺失。`TIME_HOUR`、`TIME_MIN` 和 `TIME_SEC` 也是原生标量规则目标，各自固定格式化为两个 ASCII 十进制数字。

`TIME_EPOCH` 仍是独立的 Unix 秒数标量。这些本地民用时间变量不会改变 `TIME_HOUR` 或 epoch 的语义。

`TIME` 民用时间组件（包括 `TIME_YEAR`、`TIME_MON`、`TIME_DAY` 和 `TIME_WDAY`）使用相同的本地时区投影，因此遵循常见的 Unix 命名 `TZ`。库不会修改进程环境；应用应在启动进程/线程前设置环境。

`TIME_YEAR` 是十进制本地年份（不假设固定宽度）；`TIME_MON` 是不补零的月份 `1`–`12`；`TIME_DAY` 是补零的日期 `01`–`31`；`TIME_WDAY` 是 ISO 星期 `1`（星期一）至 `7`（星期日）。它们是普通标量目标，不接受带键形式。本实现子集不支持其他日期/时间变量或宏。
