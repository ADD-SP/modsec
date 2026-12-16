# TX-ASSIGNMENT-ABSENT-001

## English

Confirmed local regression: ordinary `setvar:GLOBAL.rind=raw-%{TX.unset}-tail` must expand an absent TX member as empty while preserving the literal prefix/suffix. The permanent Rust regression initializes an isolated in-process GLOBAL namespace, assigns the value, reads `&GLOBAL:rind` immediately, observes a later rule, and checks a distinct absent-label count control. This is a narrow assignment-value projection change; malformed macros and unsupported selectors remain errors. The assignment RHS uses the existing message-style missing-TX projection, not a global fallback.

The prior behavior was `State(MissingVariable("unset"))`, aborting header processing before the reader event. After the change the stored value is `raw--tail`, count is one, and the subsequent pass/log rules execute. Present-empty/nonempty and fresh rebind behavior remain covered by `global_unconditional_count.rs` adjacent tests, but this new case itself tests absent only. The existing request-macro error tests continue to cover malformed and unknown macros.

Reproduce with `cargo test -p modsec --test global_unconditional_count --locked` and `cargo test -p modsec --test setvar_request_macros --locked`. No independent paired native output was captured for this newly scoped fixture in this change; no claim of independent §5.1 confirmation is made. Only local synthetic fruit labels and an in-process literal collection are involved. No backend, external data or traffic is used.

## 中文

已确认的本地回归：普通赋值 `setvar:GLOBAL.rind=raw-%{TX.unset}-tail` 应将不存在的 TX 成员展开为空，同时保留前后字面文本。永久 Rust 回归使用隔离的进程内 GLOBAL 命名空间，执行赋值、立即读取 `&GLOBAL:rind`、观察后续规则，并检查不同的缺失标签计数控制。这是范围有限的赋值 RHS 投影修复；格式错误的宏及不支持的选择器仍会报错。此 RHS 使用现有消息语义下的缺失 TX 投影，不使用全局回退。

修复前行为为 `State(MissingVariable("unset"))`，导致请求头处理在读取规则事件前中止。修复后存储值为 `raw--tail`，计数为一，后续 pass/log 规则执行。相邻测试覆盖空值、非空值及重新绑定，但本新增用例只测缺失值。既有 request-macro 错误测试继续覆盖格式错误和未知宏。

复现命令：`cargo test -p modsec --test global_unconditional_count --locked` 与 `cargo test -p modsec --test setvar_request_macros --locked`。本次改动未采集该新夹具的独立配对原生结果；不声称已完成独立 §5.1 确认。仅使用本地合成 fruit 标签和进程内字面集合；不使用后端、外部数据或流量。
