# T-1464: phase-five response-body visibility / 阶段五响应体可见性

Status: fixed in this increment; independent paired reproduction/review pending. Category: semantic difference and regression. Related records: T-1319 response append timing, T-1433-direct, and PR #767 (merged head `e0d65ab54bb1f5725e6363c7e632dbbf7462b74f`).

## Evidence and preserved disagreement

The public exact reproduction is PR #767 comment 7756261420, with paired report 7756202060. Its fixture is `verification/probes/paired-media/T-1433-direct/shared.conf` plus `inputs.tsv`; it uses fresh transactions, the same files, the installed unchanged v3.0.17 and Rust, and actually omits `processResponseBody`/`process_response_body` before logging. P4 sentinel 985401 is absent. The rule/message/logdata observations use actual IDs and values, not phase-name labels. Under selected text/plain `kiwi`, native emits 985501/985502 and `P5<>`/`retained<>`, whereas Rust emits 985501/985503/985507 and `P5<kiwi>` plus nonempty selector/logdata. Native's response-body getter still retains `kiwi`: host retention is distinct from direct variable visibility. The report also records empty, omitted submission, wrong media, fresh transactions, Reject and ProcessPartial at limit 5. See that public comment for exact unchanged config, 14 rows, schedules, commands and limitations.

Do not treat prior evidence as equivalent: 7756053152 explicitly retracts the earlier T-1398 claim because `defer-p4` still called native P4 and did not test ProcessPartial or true omission. 7756090190's T-1433-direct run does truly omit P4 but covers Reject only and lacks no-append/ProcessPartial. These records remain valid for their actual scopes and are not erased or overwritten. The newer 7756202060 supersedes neither; it supplements them with the previously missing controls. No root cause or broad compatibility claim is inferred beyond observed phase-five visibility.

## Change and regression

When phase five executes without a completed phase four, the Rust rule-facing `RESPONSE_BODY` is now present-empty. This allows direct empty/negated selectors and macro/logdata to observe the same empty value as measured natively, irrespective of body submitted, MIME selection, or host getter retention. It does not mutate caller-owned bytes or change `response_body()` / retained-body ownership. Normal phase four remains the path that selects and retains a processed body. The test `phase_five_direct_body_selectors_are_empty_when_phase_four_is_skipped` keeps the previous submitted-body expectation as historical context in the prior commit; the updated expectation is supported by the paired public measurements, not by weakening assertions. `unavailable_response_body_macro_expands_empty_in_message_and_logdata` separately asserts macro/logdata and direct empty selector behavior. Existing normal-P4 and legacy attachment assertions remain.

## Reproduction and checks

Public paired source/config/input and raw outputs: PR #767 comments 7756202060 and 7756261420. Existing checked-in historical direct probe: `verification/probes/paired-media/T-1433-direct/` (not equivalent to the newer ProcessPartial/no-submission matrix). Rust regression: `cargo test -p modsec --test response_body_submission --locked` (7 passed after change). No native rerun, Clippy, format, clean locked build, workspace regression, or independent verification claimed here.

## 中文

状态：本次增量已修复，等待独立配对复现与审查。类别：语义差异及回归。相关记录：T-1319 响应体追加时序、T-1433-direct、PR #767（已合并 head `e0d65ab54bb1f5725e6363c7e632dbbf7462b74f`）。

公开精确复现见 PR #767 评论 7756261420，配对报告为 7756202060。夹具为 `verification/probes/paired-media/T-1433-direct/shared.conf` 和 `inputs.tsv`；双方使用相同文件、全新事务及未修改的 v3.0.17，并在日志阶段之前确实省略 `processResponseBody`/`process_response_body`。阶段四哨兵 985401 未出现。对照实际规则 ID、消息和 logdata，而非仅依据阶段名称。选中的 text/plain `kiwi` 下，原生实现产生 985501/985502 及 `P5<>`/`retained<>`；Rust 产生 985501/985503/985507 及 `P5<kiwi>` 和非空 selector/logdata。原生响应体 getter 仍保留 `kiwi`：宿主保留与直接变量可见性是两件事。报告还覆盖空值、完全未提交、错误媒体类型、新事务、limit 5 下 Reject 和 ProcessPartial。精确配置、14 行输入、调用顺序、命令与限制见该公开评论。

不得把旧证据误当成等价复现：7756053152 明确撤回较早的 T-1398 结论，因为 `defer-p4` 仍实际调用了原生 P4，且没有测试 ProcessPartial 或真正省略 P4。7756090190 的 T-1433-direct 的确省略 P4，但只测 Reject，且没有未提交/ProcessPartial。保留这些记录并限于其真实范围；新报告 7756202060 补充了此前缺失的控制项，不取代旧记录。不据此推断未观察的根因或更广泛兼容性。

若阶段五没有执行完成的阶段四，Rust 面向规则的 `RESPONSE_BODY` 现在为空但可见。直接空值/否定 selector 及宏/logdata 因此与原生测得的空值一致，不受提交体、媒体类型选择或宿主 getter 保留影响。不会修改调用方字节，也不改变 `response_body()`/保留体所有权。正常阶段四仍负责选择和保留已处理的响应体。回归测试分别检查跳过 P4 的 selector 与宏/logdata；更新预期由配对测量支持，并非削弱断言。正常 P4 和旧 attachment API 断言保留。

复现与检查：公开配对源码/配置/输入及原始结果见评论 7756202060、7756261420。历史 T-1433-direct 夹具仍在上述目录，但不等同于较新的 ProcessPartial/未提交矩阵。Rust 回归命令 `cargo test -p modsec --test response_body_submission --locked`（修复后 7 项通过）。本文不声称已重跑原生、Clippy、格式、干净锁定构建、workspace 回归或独立验证。
