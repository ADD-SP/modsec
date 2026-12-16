# REPEAT-PHASE-LOG-001 — explicit response-header phase replay

## English

- Category/status: semantic difference; phase 3 scoped remediation (phase 4/5 remain open).
- Root: native public phase calls evaluate matching pass/log rules on each invocation; Rust's shared phase runner intentionally returns `Continue` without evaluation once its processed bit is set. This is an execution guard, not a logging sink behavior.
- Public evidence: PR #833 comment #7760474006; paired unmodified v3.0.17 / Rust observation at product SHA `734426cd2e1eacae7b411b10900e7ba3e9ca9f27`.
- Expected repeated phase-3 message IDs: `[963103,963103]`; prior Rust: `[963103]`. Shared rules/inputs, fruit labels, raw observed outputs and reproduction commands are in that public comment and its artifact `5b59fc5f-35a1-4dd3-95c5-8a0e4b179d14`.
- Change: preserve the default once-only `process_response_headers`; add explicit `reprocess_response_headers` against the same immutable input. It does not reopen response attachment. Permanent regression asserts default idempotence, explicit second message, and typed invocation ordinals.
- Validation: `cargo test --locked -p modsec --test phase_call_observer`; `cargo test --workspace --locked`.
- Limitation: phase 4/5 repeat behavior is not implemented by this scoped change. Native is v3.0.17. No security or live-traffic testing.

## 中文

- 类别/状态：语义差异；本次仅修复第 3 阶段（第 4/5 阶段仍待处理）。
- 根因：原生公开阶段调用每次都会求值匹配的 pass/log 规则；Rust 共享阶段执行器在处理标记已设置后有意直接返回 Continue。这是执行保护，不是日志接收器行为。
- 公开证据：PR #833 评论 #7760474006；产品 SHA `734426cd2e1eacae7b411b10900e7ba3e9ca9f27` 上与未修改 v3.0.17 的配对观察。
- 第 3 阶段重复后的预期消息 ID：`[963103,963103]`；修复前 Rust：`[963103]`。相同规则/输入、果实名标签、原始观察和复现命令见公开评论及工件 `5b59fc5f-35a1-4dd3-95c5-8a0e4b179d14`。
- 修改：保留默认仅执行一次的 `process_response_headers`，新增显式 `reprocess_response_headers`，针对同一不可变输入重新求值，且不重新开放响应附件。
- 验证：`cargo test --locked -p modsec --test phase_call_observer`；`cargo test --workspace --locked`。
- 限制：本次未实现第 4/5 阶段重复行为。参照为 v3.0.17；未进行安全或真实流量测试。
