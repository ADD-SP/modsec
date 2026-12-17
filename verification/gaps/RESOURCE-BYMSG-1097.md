# Named RESOURCE target additions by message / 按消息增加命名 RESOURCE 目标

## Scope / 范围

This is a finite FAST-stage compatibility increment for exactly one positive, ordinary named `RESOURCE:<label>` selector appended by `SecRuleUpdateTargetByMsg` to a rule whose original comparison is an ordinary request-header target. It does not add patterns, exclusions, other namespaces, or `RESOURCE` additions to scalar-TX rules. Existing original targets stay in declaration order before the added target.

这是一个有限的 FAST 阶段兼容性增量：`SecRuleUpdateTargetByMsg` 仅可向原始目标为普通请求头比较的规则追加一个正向、普通命名 `RESOURCE:<label>` 选择器。不支持模式、排除项、其他命名空间，也不支持向标量 TX 规则追加 RESOURCE。原始目标仍按声明顺序排在新增目标之前。

## Behavior / 行为

- The directive accepts quoted or bare `RESOURCE:<label>` and retains its exact message-selector matching behavior. An inexact/case-changed message does not alter the rule.
- A selected label participates as an additional candidate using the transaction's existing RESOURCE binding, including the existing unbound and missing-member semantics. A missing member is not manufactured into a value.
- Original-only, addition-only and both-candidate matches preserve observable candidate metadata and effect order. The public `MATCHED_VAR_NAME` for a selected member is `RESOURCE:<expanded-collection-key>::::<label>`; an unbound member uses `RESOURCE:::::<label>`. TX `setvar` effects replay for each matching candidate, so an original and added match both contribute.
- Unsupported empty, pattern, excluded, or scalar-TX forms remain load errors. No loading-only placeholder or silent skip is used.

- 指令接受带引号或不带引号的 `RESOURCE:<label>`，并保留精确消息选择器的匹配语义。消息大小写不同或不精确时不影响规则。
- 命名标签作为额外候选项，使用事务已有的 RESOURCE 绑定及既有未绑定/缺失成员语义；缺失成员不会被伪造成值。
- 仅原始目标、仅新增目标及两者同时匹配时，均保留可观察候选元数据和效果顺序。选中成员的公开 `MATCHED_VAR_NAME` 为 `RESOURCE:<展开后的集合键>::::<label>`；未绑定成员为 `RESOURCE:::::<label>`。TX `setvar` 效果按每个匹配候选重放，因此原始目标和新增目标均匹配时都会产生效果。
- 空名称、模式、排除项和标量 TX 形式仍明确报加载错误；不会使用仅加载的占位实现，也不会静默跳过。

## Paired evidence / 对照证据

The cited public PR discussion item is comment `7802315262` on PR `#1097`. The full public body is retained in `RESOURCE-BYMSG-1097/initial-pair/public-1097-comment.txt` (SHA-256 `871b07c32173e1fe7f569cbcd0444c975abeae49a419d8ccae4b402fad310dfa`). It reports native acceptance and Rust rejection but supplies no exact fenced rule/input bytes or historical diagnostic fixture. The evidence therefore uses explicitly disclosed synthetic reconstructions, not a claim to reproduce unavailable historical bytes.

引用的公开 PR 讨论项为 PR `#1097` 的评论 `7802315262`。完整公开正文保存在 `RESOURCE-BYMSG-1097/initial-pair/public-1097-comment.txt`（SHA-256 `871b07c32173e1fe7f569cbcd0444c975abeae49a419d8ccae4b402fad310dfa`）。评论报告原生实现接受而 Rust 拒绝，但没有提供精确 fenced 规则/输入字节或历史诊断夹具。证据使用明确披露的合成重建，并不声称复现不可获得的历史字节。

The participating Designer measured BEFORE against task base `3e04e6f60abf89b8cf7824055f16b93b424ac3d4`, then measured AFTER at production checkpoint `3f2ccfd8ced2b8da61b9e128235cb8e406c04dd3`. Both sides source-built public C++ and Rust safe consumers, using the same restored physical rule/input files per paired run and installed unmodified ModSecurity v3.0.17. The BEFORE/initial AFTER source evidence and ordered raw records are in `RESOURCE-BYMSG-1097/initial-pair/`; the earlier AFTER intentionally records the two initial mismatches, not parity. Final AFTER reported 7/7 accepted configurations, 56 transactions, 112 Rust phase completions, 156 ordered public messages, and 28/28 explicit witnesses. The native rerun matched the original native observations. Final raw records, clients, inputs, hashes, normalized/assertion data, and exact-endpoint report are preserved in `RESOURCE-BYMSG-1097/final-pair/REPORT-AFTER2.md` and its sibling source bundle. Archive SHA-256 is `7167831001d8cdea8566a0021d23f333c8b4036953a38991aa1b855fe8f20ac0`; it was copied unchanged from Designer artifact `5224bbe3-e11c-4303-8860-843dbcc13fd1`. This is author-participating evidence, not independent verification. Cross-turn inode continuity is not claimed.

参与设计的 Designer 先在任务基线 `3e04e6f60abf89b8cf7824055f16b93b424ac3d4` 测量 BEFORE，再在生产检查点 `3f2ccfd8ced2b8da61b9e128235cb8e406c04dd3` 测量 AFTER。两端均从源码构建公开 C++ 与 Rust 安全消费者；每次成对运行使用相同的恢复后物理规则/输入文件，并使用已安装、未修改的 ModSecurity v3.0.17。BEFORE/初次 AFTER 源证据及有序原始记录位于 `RESOURCE-BYMSG-1097/initial-pair/`；初次 AFTER 如实保留两个初始差异，并非兼容结论。Designer 报告最终 AFTER 为 7/7 配置接受、56 个事务、Rust 112 次阶段完成、156 条有序公开消息和 28/28 项显式见证。原生端复测与原始 native 观测一致。最终原始记录、消费者源码、输入、哈希、规范化/断言数据及精确端点报告保存在 `RESOURCE-BYMSG-1097/final-pair/REPORT-AFTER2.md` 及其同级源码包中。包 SHA-256 为 `7167831001d8cdea8566a0021d23f333c8b4036953a38991aa1b855fe8f20ac0`，从 Designer 产物 `5224bbe3-e11c-4303-8860-843dbcc13fd1` 原样复制。此为参与实现者的对照证据，不是独立验证。不声称跨轮 inode 连续性。

## Implementation and test limits / 实现及测试边界

The implementation adds the supported target during compilation and resolves it at runtime through the existing RESOURCE store/binding. Tests are in the existing shared `target_update` binary and cover selected/missing/changed labels, original-only/addition-only/both, ordering/metadata, later TX effects, phase progression, exact-message negative control, quoted/bare syntax, and rejection of out-of-scope target forms. Existing missing-member and unrelated scalar-TX behavior remains covered by the suite. No unsafe/FFI code, dependencies, or §6.4 inventory objects changed.

实现于编译时登记受支持目标，并在运行时通过现有 RESOURCE 存储/绑定解析。测试位于既有共享 `target_update` 测试二进制，覆盖选中/缺失/变更标签、仅原始/仅新增/同时匹配、顺序/元数据、后续 TX 效果、阶段推进、精确消息负例、带引号/裸形式及范围外目标的拒绝。套件仍覆盖既有缺失成员和无关标量 TX 行为。没有修改 unsafe/FFI 代码、依赖或 §6.4 清单对象。

Commands run on this increment include `cargo test -p modsec --test target_update --locked` (53 passed), `cargo test -p modsec --test phase1 --locked` (102 passed, including the existing ID 1001/403 GET/POST/GET regression), `cargo test --workspace --locked` (passed), `cargo clippy --workspace --all-targets --locked -- -D warnings` (passed), `RUSTFLAGS='-D warnings' cargo build --workspace --locked` (passed), and `cargo +nightly fmt --all -- --check` (passed). A clean container copied the exact checked-in changed source/test files from checkpoint `528a187243de22efa08446ea7abaa797fdc78350` onto task-base sources and passed the locked workspace build and `target_update` tests (53 passed). No audit/CRS/random/coverage/Safety/final-acceptance claim is made.

本增量执行的命令包括：`cargo test -p modsec --test target_update --locked`（53 项通过）、`cargo test -p modsec --test phase1 --locked`（102 项通过，含既有 ID 1001/403 GET/POST/GET 回归）、`cargo test --workspace --locked`（通过）、`cargo clippy --workspace --all-targets --locked -- -D warnings`（通过）、`RUSTFLAGS='-D warnings' cargo build --workspace --locked`（通过）及 `cargo +nightly fmt --all -- --check`（通过）。干净容器将检查点 `528a187243de22efa08446ea7abaa797fdc78350` 的精确已提交变更源文件/测试复制到任务基线源码上，锁定依赖 workspace build 和 `target_update` 测试均通过（53 项）。不声称已执行 audit/CRS/随机/覆盖率/Safety/最终验收。
