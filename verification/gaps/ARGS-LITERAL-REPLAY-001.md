# ARGS-LITERAL-REPLAY-001 — ordinary combined literal-key action order

- Category: semantic difference; status: implemented, pending independent integrated confirmation.
- Task: T-2609. Same root/scope as T-2606's retained ARGS-KEYED-TX-ORDER-001, public PR #1254; this is a supplemental fresh matrix, not a second independent gap or closure claim. Earlier evidence is unchanged.
- Discovery baseline: ef0004b1564320407327178b85692397eb3a2b65.
- Scope: positive ordinary standalone phase-1 literal ARGS selector, query-only repeated matching values, no target updates.
- Minimal input: `ARGS:fruit @contains pea` with adjacent ordinary TX assignments and `/fruit?fruit=pear&fruit=peach`; complete rules in [rules.template](ARGS-LITERAL-REPLAY-001/rules.template).
- Native: trace `|peach|pear`; baseline Rust: `|pear|peach`. Same-rule singular context `ARGS:fruit=pear` agrees. Duplicate/reverse/interleaved/miss controls and later readback preserved.
- Fix: reverse action scheduling indices only, not matched occurrence storage. No dependencies or unsafe code changed; §6.4 indirect-object assessment belongs to the exact-head review process.
- Raw baseline/native/fixed observations, provenance, commands, bounds and permanent regression links: [English](ARGS-LITERAL-REPLAY-001/README.md), [中文](ARGS-LITERAL-REPLAY-001/README.zh-CN.md). Regressions: `ordinary_macro_setvars::literal_combined_replay`.
- No claim for adjacent open patterns: [selection](ARGS-PATTERN-SELECTION-001.md), [context](ARGS-GET-PATTERN-CONTEXT-001.md).

中文摘要：同根因补充记录，保留此前证据。普通第一阶段仅查询字面 ARGS 键重复命中的 TX 执行顺序与官方不同；仅反转副作用调度索引，单值上下文及来源不变。修复待独立集成复验后方可关闭。
