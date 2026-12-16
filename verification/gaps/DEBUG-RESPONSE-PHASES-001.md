# DEBUG-RESPONSE-PHASES-001: level-four evaluator outcomes for response phases

- Category: semantic difference; status: repair proposed in PR #862, awaiting independent review and integrated retest.
- Scope: ordinary phase-3 and phase-4 evaluator outcomes at debug level four; fruit labels only.
- Discovered on: `805b512e242e260c2eeb25490431dccc6da6cac4`; implementation first repaired at `e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5`; regression controls last updated at `294ba01bff8ceb35d6195a9182f425ccce4a9fa2`.

## Reproduction and outcome

The permanent regression `crates/modsec/tests/debug_log_response_phases.rs` uses public `Engine`, ruleset, transaction and `Observer` APIs (three integration tests). Its level-four test exercises ordinary `pass,log` phase-3 response-header and phase-4 response-body rules on apple/pear and absent values; it asserts matched and missed results, correct per-transaction attribution, once-only outcomes, and retained messages independently. A second test configures level zero and a `nolog` match: the retained channel is empty, the callback reports its match with nonzero transaction ID, and the diagnostic file has no evaluator records. A third first checks the typed `LoadErrorKind::Syntax` for invalid debug-level configuration, then successfully loads a fresh level-zero ruleset, processes a fresh phase-1 GET transaction and verifies no retained messages. This is specifically a load-error-then-fresh-success control, not a runtime-transaction-error recovery test. The evaluator supplies genuine outcomes; collection is not replayed and caller input values are not logged.

An independent native paired study (agent-3981) reports installed ModSecurity 3.0.17 versus Rust before/after on four fresh transactions (apple, pear, absent, apple): native emitted 40 outcomes (16 phase 1/2, 12 phase 3, 12 phase 4); Rust emitted 16 before and 40 after, with exact normalized tuple equality after. Retained and callback channels were separately equal (14 each; six response-stage); misses produced outcomes without messages. Level zero emitted no diagnostic bytes. Invalid debug level rejected without transaction outcomes. Repeated phase invocation produced 64 native outcomes but Rust remained once-only (40 outcomes); this known replay limitation is not addressed.

Paired study: installed ModSecurity 3.0.17 versus Rust before/after on four fresh transactions (apple, pear, absent, apple): native emitted 40 outcomes (16 phase 1/2, 12 phase 3, 12 phase 4); Rust emitted 16 before and 40 after, with exact normalized ordered outcome tuple equality after. Retained and callback channels were separately equal (14 each; six response-stage); misses produced outcomes without retained messages. Level zero emitted no diagnostic bytes; invalid debug level rejected at load. Repeat phase invocation yielded 64 native versus 40 Rust outcomes and is explicitly outside scope. Reproduction uses shared physical rules/configs/inputs and fixed `/tmp/t1666-response-study/debug.log`; raw streams, versions, exact commands and executable reproduction/normalization scripts are archived in `verification/gaps/DEBUG-RESPONSE-PHASES-001/paired/` (archive SHA-256 `8ef73704fd1064826dc2f3a12528f3c9191bc7ef9412e38c31b95b4d004f779e`). Run `sha256sum -c SHA256SUMS` and `bash reproduce.sh /workspace` from the extracted archive directory; see bilingual READMEs. This is participating-designer evidence, not independent verification.

On PR head `294ba01bff8ceb35d6195a9182f425ccce4a9fa2`, the following were independently rerun by the author: `cargo test -p modsec --test debug_log_response_phases --locked` (3 passed); `cargo test --workspace --locked` (passed, including doctests); `RUSTFLAGS=-Dwarnings cargo check --workspace --locked --all-targets` (passed); `cargo clippy --workspace --all-targets --locked -- -D warnings` (passed); `cargo +nightly fmt --all -- --check` (passed). Native pairing is not claimed as independent acceptance. §6.4 impact: safe Rust diagnostic path and safe integration tests only; no project-authored unsafe object, FFI or dependency changes.

## 中文

# DEBUG-RESPONSE-PHASES-001：四级诊断记录响应阶段求值结果

- 类别：语义差异；状态：PR #862 提出修复，等待独立审查及集成复验。
- 范围：四级诊断中的普通 phase 3、phase 4 求值结果；仅限水果标签。
- 发现版本：`805b512e242e260c2eeb25490431dccc6da6cac4`；实现修复版本：`e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5`；回归控制最后更新版本：`294ba01bff8ceb35d6195a9182f425ccce4a9fa2`。

## 复现与结果

永久回归 `crates/modsec/tests/debug_log_response_phases.rs`（三个集成测试）使用公开的 `Engine`、规则集、事务和 `Observer` API。四级诊断测试以普通 `pass,log` phase 3 响应头、phase 4 响应体规则覆盖 apple/pear 和缺失值，断言匹配/未匹配、按事务正确归属、只记录一次，并独立检查保留消息。第二个测试使用零级别及 `nolog` 匹配：保留消息为空，回调单独报告非零事务 ID 的匹配，而诊断文件没有求值记录。第三个测试先检查无效诊断级别产生类型化 `LoadErrorKind::Syntax`，再成功加载新的零级别规则集，处理新的 phase 1 GET 事务并确认没有保留消息。此项具体验证“加载错误后新事务成功”，不等同于运行时事务错误恢复。求值器提供真实结果，不重放求值，也不记录调用方输入值。

配对研究：在安装的 ModSecurity 3.0.17 与 Rust 修复前/后版本间，以四个独立事务（apple、pear、缺失、apple）比较：原生 40 条结果（phase 1/2 共 16，phase 3 为 12，phase 4 为 12）；Rust 修复前 16 条、修复后 40 条，规范化有序结果元组完全相同。保留消息与回调分别相同（各 14 条，其中响应阶段各 6 条）；未匹配也产生求值结果但无保留消息。零级别无诊断字节；无效级别在加载时拒绝。重复调用阶段为原生 64 条、Rust 40 条，明确不在范围内。复现使用相同物理规则/配置/输入文件以及固定 `/tmp/t1666-response-study/debug.log`；原始流、版本、命令和可执行复现/规范化脚本存于 `verification/gaps/DEBUG-RESPONSE-PHASES-001/paired/`，归档 SHA-256 为 `8ef73704fd1064826dc2f3a12528f3c9191bc7ef9412e38c31b95b4d004f779e`。在解压目录运行 `sha256sum -c SHA256SUMS` 和 `bash reproduce.sh /workspace`；详见中英文 README。该研究由参与设计者完成，不是独立验收。

作者在 PR head `294ba01bff8ceb35d6195a9182f425ccce4a9fa2` 上重新运行：`cargo test -p modsec --test debug_log_response_phases --locked`（3 项通过）；`cargo test --workspace --locked`（通过，含文档测试）；`RUSTFLAGS=-Dwarnings cargo check --workspace --locked --all-targets`（通过）；`cargo clippy --workspace --all-targets --locked -- -D warnings`（通过）；`cargo +nightly fmt --all -- --check`（通过）。原生配对不作为独立验收。§6.4 影响：仅安全 Rust 诊断路径及安全集成测试；不涉及项目自有 unsafe、FFI 或依赖变更。
