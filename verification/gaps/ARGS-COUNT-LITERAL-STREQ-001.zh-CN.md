# `&ARGS` 计数的字面字符串相等

- **状态：** 已实现引擎修复；等待独立验证。
- **范围：** 普通 `&ARGS` 计数目标使用字面量 `@streq`，包括计数为零，同时保留数值计数行为。不扩展其他计数目标或字符串操作符。
- **发现：** PR #705 公开证据评论 `7752144306` 及不可变 T-1284 检出 `e615e1d31f182a7257e95f71473ea7def24c2a44` 中的 `verification/gaps/XML-ARGS-STAGES-001.md` 记录：原生引擎接受普通 XML fixture 第 13 行的 `&ARGS "@ge 0"`，Rust 则以 `unsupported count target` 拒绝。fixture 为 `<root><fruit>apple</fruit></root>`，使用 XML `OnlyArgs`；原生阶段 2 和阶段 5 轨迹包含 `&ARGS` 计数匹配。这证明限制过宽，并不证明所有计数操作符均受支持。
- **修复前：** 普通 `&ARGS "@streq 1"` 因仅请求头计数族允许字符串操作符而在加载时失败。
- **修复后：** 仅允许 `ARGS` 计数族使用 `@streq`；执行复用现有请求计数求值器及字符串操作路径。数值计数不变，其他集合和操作符仍受原验证限制。
- **回归：** `cargo test -p modsec --test transaction_readback args_count_accepts_literal_string_equality_without_widening_other_counts --locked` 检查计数为 1、0、不匹配计数及数值 `@eq` 控制，并使用独立事务。保留的 XML fixture 覆盖阶段 2 和 5，但计数比较符为数值型；本文不声称重新执行了配对 XML 阶段 5 规则。
- **对照限制：** 公开证据记录了原生 v3.0.17 接受并执行，以及 Rust 对保留 fixture 的加载拒绝；本次自测仅运行 Rust。尚未在同一规则文件及输入上独立配对重放，仍需独立审查/验证。
