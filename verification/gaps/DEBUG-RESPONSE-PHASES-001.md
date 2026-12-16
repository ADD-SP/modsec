# DEBUG-RESPONSE-PHASES-001: level-four evaluator outcomes for response phases

- Category: semantic difference; status: repaired in PR #862, awaiting independent review and integrated retest.
- Scope: ordinary phase-3 and phase-4 evaluator outcomes at debug level four; fruit labels only.
- Discovered on: `805b512e242e260c2eeb25490431dccc6da6cac4`; repaired at `e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5`.

## Reproduction and outcome

The permanent regression `crates/modsec/tests/debug_log_response_phases.rs` uses the public `Engine`, ruleset and transaction APIs. Ordinary `pass,log` rules test matched and missed apple/pear response headers and bodies in phases 3 and 4. It asserts each genuine evaluator outcome is recorded once. The evaluator already supplies the outcome; this change enables the existing diagnostic collection on all phases when debug logging is configured. No reevaluation or input-value logging is introduced.

An independent native paired study (agent-3981) reports installed ModSecurity 3.0.17 versus Rust before/after on four fresh transactions (apple, pear, absent, apple): native emitted 40 outcomes (16 phase 1/2, 12 phase 3, 12 phase 4); Rust emitted 16 before and 40 after, with exact normalized tuple equality after. Retained and callback channels were separately equal (14 each; six response-stage); misses produced outcomes without messages. Level zero emitted no diagnostic bytes. Invalid debug level rejected without transaction outcomes. Repeated phase invocation produced 64 native outcomes but Rust remained once-only (40 outcomes); this known replay limitation is not addressed.

Commands on the repaired revision: `cargo test --workspace --locked`; `env RUSTFLAGS=-Dwarnings cargo check --workspace --locked --all-targets`; `cargo +nightly fmt --all -- --check`. Results: pass. The source-only paired evidence, raw streams, shared configs/inputs, versions, exact commands and executable reproduction/normalization scripts are archived in `verification/gaps/DEBUG-RESPONSE-PHASES-001/paired/` (SHA-256 `8ef73704fd1064826dc2f3a12528f3c9191bc7ef9412e38c31b95b4d004f779e`). The study was performed by a participating designer, not an independent verifier; repeat invocation remains a documented limitation. See its bilingual README for exact scope and commands.

## 中文

# DEBUG-RESPONSE-PHASES-001：四级诊断记录响应阶段求值结果

- 类别：语义差异；状态：PR #862 已修复，等待独立审查及集成复验。
- 范围：四级诊断中的普通 phase 3、phase 4 求值结果；仅限水果标签。
- 发现版本：`805b512e242e260c2eeb25490431dccc6da6cac4`；修复版本：`e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5`。

## 复现与结果

永久回归 `crates/modsec/tests/debug_log_response_phases.rs` 使用公开的 `Engine`、规则集和事务 API。普通 `pass,log` 规则在 phase 3 和 phase 4 测试 apple/pear 响应头与响应体的匹配及未匹配情况，并断言每个真实求值结果只记录一次。修改仅在启用诊断时允许现有收集路径覆盖所有阶段；求值器提供真实结果，不重放求值，也不记录输入值。

独立原生配对研究（agent-3981）报告：对安装的 ModSecurity 3.0.17 与 Rust 修复前后版本，以四个新事务（apple、pear、缺失、apple）比较；原生共输出 40 条结果（phase 1/2 为 16，phase 3 为 12，phase 4 为 12），Rust 从修复前 16 条变为修复后 40 条，规范化元组完全相同。保留记录与回调通道分别比较且相同（各 14 条，其中响应阶段 6 条）；未匹配规则仍有求值结果但无消息。零级别无诊断字节。无效诊断级别配置被拒绝，未产生事务结果。重复调用阶段时原生输出 64 条，而 Rust 仍为 40 条；这是现有重放语义限制，不在本次范围内。

修复版本命令：`cargo test --workspace --locked`；`env RUSTFLAGS=-Dwarnings cargo check --workspace --locked --all-targets`；`cargo +nightly fmt --all -- --check`。均通过。原生研究报告目前仅由 agent-3981 通过消息提供，尚未归档可复现的原始数据及完整命令/配置，因此配对研究结论尚未独立核验，也不构成完整 §5.3 证据。
