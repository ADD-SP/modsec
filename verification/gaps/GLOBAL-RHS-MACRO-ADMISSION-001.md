# GLOBAL assignment RHS macro admission — GLOBAL-RHS-MACRO-ADMISSION-001

## English

- **Category/status:** First-phase semantic admission correction; awaiting independent review and native recheck.
- **Scope:** Ordinary isolated literal `setvar:GLOBAL.member=value` actions only. Macro families are checked at load time in both compiler action-lowering paths. Unknown families and the empty `TX.` selector are typed `LoadError`s with the source line. This does not alter message/logdata or other macro contexts, GLOBAL member lookup, assignment delimiters, or TX destinations.
- **Evidence:** Historical native v3.0.17 observation in `GLOBAL-ASSIGNMENT-RHS-001.md` and task evidence states the native loader rejects `%{TX.}` and `%{UNRECOGNIZED.quince}` in this context; prior Rust revisions accepted them and later raised typed transaction `InvalidName`/`InvalidMacro`. This implementation adds permanent regression coverage for both load-time errors, retained line, known `REQUEST_METHOD`, and unchanged acceptance in `msg`. Existing `global_keyed_reader.rs` cases retain GLOBAL present, missing, and empty members, framed missing-member expansion, repeated assignments, adjacent readback rules, positive/miss/fresh transactions, and malformed GLOBAL member typed runtime evidence.
- **Rust command/result:** `cargo test -p modsec --test global_keyed_reader --locked` — 18 passed on this change before checkpoint; `cargo clippy -p modsec --all-targets --locked -- -D warnings` passed; nightly format check is pending after formatting.
- **Native boundary:** No new native executable probe was run for this increment. The historical raw comparison artifact and environment are cited in `GLOBAL-ASSIGNMENT-RHS-001.md`; the independently verified reference behavior is scoped to the recorded cases, not all macro contexts.

## 中文

- **类别/状态：** 第一阶段语义准入修正；等待独立审查及原版复核。
- **范围：** 仅针对普通、独立的字面量 `setvar:GLOBAL.member=value` 动作。在两个编译动作降低路径中于加载时检查宏族。未知宏族和空 `TX.` 选择器会产生带源代码行号的强类型 `LoadError`。不改变 msg/logdata 或其他宏上下文、GLOBAL 成员查找、赋值分隔符或 TX 目标。
- **证据：** `GLOBAL-ASSIGNMENT-RHS-001.md` 中的历史 v3.0.17 观测及任务证据指出，原版加载器会拒绝该上下文中的 `%{TX.}` 和 `%{UNRECOGNIZED.quince}`；此前 Rust 版本接受后在运行期产生强类型 `InvalidName`/`InvalidMacro`。本次永久回归覆盖两种加载错误、错误行号、已知 `REQUEST_METHOD`，以及 msg 中仍接受未知引用。既有 `global_keyed_reader.rs` 用例继续覆盖 GLOBAL 成员存在、缺失、空值、缺失值定界扩展、重复赋值、相邻读回规则、正向/未命中/新事务及畸形 GLOBAL 成员的运行期错误证据。
- **Rust 命令/结果：** 本次检查点前 `cargo test -p modsec --test global_keyed_reader --locked` 为 18 项通过；`cargo clippy -p modsec --all-targets --locked -- -D warnings` 通过；格式检查将在格式化后重跑。
- **原版边界：** 本增量未重新运行原版可执行探针。历史原始对照产物及环境见 `GLOBAL-ASSIGNMENT-RHS-001.md`；独立核实的原版行为仅限记录用例，不外推到所有宏上下文。
