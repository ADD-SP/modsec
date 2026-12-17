# Missing-TX `setrsc` compatibility evidence

## English

This record covers ordinary `setrsc:%{TX.unsetfruit}` when the referenced
transaction member is absent, including the public residual reported in
ModSecurity PR #1137, comment 7806366295. The public comment does not include
the complete historical `missingtx-reduced.conf`; the participating designer
reconstructed only its specified action, POST write, direct predicate, and
937303/937304 observations. Unspecified historical bytes and the exact
reconstruction are documented in `before-evidence/REPORT.md`.

The paired designer's BEFORE evidence is preserved under `before-evidence/`
and `before-raw/`. It is author-side evidence, not an independent review.
AFTER evidence must name the exact production checkpoint. The original
publicly fenced case-only control is preserved verbatim and hash-checked; it
is adjacent scope, not the missing-TX counterexample. Runtime checks use
synthetic fruit labels, local in-memory state, and no traffic or persistent
backend.

Current Rust regression: the shared `collection_state` target tests that an
absent macro selects the empty RESOURCE key, continues the transaction, and
keeps the empty namespace distinct from a named `orchard` namespace. Literal
empty `setrsc` and bare `setrsc` remain typed load errors. Unquoted `setrsc:`
is a separately observed native syntax mismatch and is not silently changed
by this runtime fix.

## 中文

本记录验证普通动作 `setrsc:%{TX.unsetfruit}` 在所引用事务成员不存在时的
行为，并涵盖 ModSecurity PR #1137 评论 7806366295 报告的差异。该公开评论未
提供完整历史文件 `missingtx-reduced.conf`；参与测量的 Designer 仅按公开说明
重建了动作、POST 写入、直接谓词及 937303/937304 观测。未指定的历史字节和
重建细节均记录在 `before-evidence/REPORT.md`。

Designer 的 BEFORE 配对证据保存在 `before-evidence/` 和 `before-raw/`；这是
作者侧证据，不是独立审查。AFTER 证据必须注明精确生产检查点。公开评论中
实际 fenced 的 case-only 控制按原文保存并校验哈希；它是相邻范围，不是缺失
TX 反例。运行仅使用合成水果标签、本地内存状态；不发送流量，不用持久后端。

当前 Rust 永久回归位于共享 `collection_state` 测试目标：缺失宏选择空
RESOURCE 键，事务继续执行，并验证空命名空间与命名 `orchard` 命名空间隔离。
字面空 `setrsc` 和不带参数的 `setrsc` 仍是带类型的加载错误。未加引号的
`setrsc:` 是单独测得的原生语法差异，本次运行时修复不会暗中改变该行为。
