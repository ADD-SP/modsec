# RESOURCE key selection: computed empty and missing TX controls

## English

Status: open; scoped FAST investigation. The participating Designer's source-built BEFORE comparison is retained under `verification/gaps/evidence/T-2274/before/`. It is author-side evidence, not independent verification. Exact public item 1 rules are byte-verified; public items 2/3 publish prose but not complete historical rule/header bytes. The retained transactions for items 2/3 are explicitly labeled reconstructions. The report records versions, commands, physical fixture hashes, raw ordered native/Rust outputs, normalized comparisons and limits.

On base `3d5f6235fc27a3581554381b17b7be4092e966eb`, a public-shaped unbound `RESOURCE.seed=fig` write followed by selected GET reproduces: computed-empty `%{TX.bucket}` (TX.bucket absent) and present-empty `X-Label` both complete but Rust reads empty/count zero while native reads `fig`/count one; `%{TX.missing}` errors in Rust (`MissingVariable`, followed by `PreviousExecutionFailed`) while native completes and reads `fig`. Named-key controls match. See `before/REPORT-BEFORE.md` and raw/normalized records. The AFTER run is pending at production checkpoint `8316bbf358f7220499a1b647c811e8cc9354ef98`.

The first production checkpoint narrowly changes `initcol:resource` macro expansion so an absent, valid TX label resolves to empty bytes in that key expression. It retains the strict public TX state API and leaves other macro expansion paths unchanged. Regression is in the existing `resource_binding_action` binary. Computed-empty collection read/write parity is still unresolved. No conclusion is made about general selector behavior, other namespaces, setrsc, empty operands, full logs, or broad compatibility. No FFI/unsafe/dependency changes; no §6.4 objects are affected.

## 中文

状态：开放；FAST 范围内的定向调查。参与设计者以源码构建的 BEFORE 对照材料保存在 `verification/gaps/evidence/T-2274/before/`，属于作者侧证据，不是独立复验。公开条目 1 的规则已逐字节核实；公开条目 2/3 仅公布叙述，没有完整历史规则和请求头字节。对应的留存事务明确标注为重构用例。报告保留版本、命令、物理夹具哈希、按序原始 Rust/native 输出、规范化比较及范围限制。

在基线 `3d5f6235fc27a3581554381b17b7be4092e966eb` 上，先无绑定写入 `RESOURCE.seed=fig`，再执行选择性 GET，可复现：TX.bucket 缺失导致 `%{TX.bucket}` 为空，以及存在但为空的 `X-Label`，两者 Rust 均成功完成但读到空值/计数零，native 读到 `fig`/计数一；`%{TX.missing}` 则使 Rust 返回 `MissingVariable`，后续阶段为 `PreviousExecutionFailed`，native 成功完成并读到 `fig`。命名键控制一致。详见 `before/REPORT-BEFORE.md` 及原始/规范化记录。生产检查点 `8316bbf358f7220499a1b647c811e8cc9354ef98` 的 AFTER 对照待完成。

首个生产检查点仅调整 `initcol:resource` 宏展开：有效但不存在的 TX 标签在该键表达式中解析为空字节。严格的公开 TX 状态 API 和其他宏展开路径保持不变。回归测试位于既有 `resource_binding_action` 测试二进制中。计算为空的集合读写兼容性仍未解决。本文不推断通用选择器、其他命名空间、setrsc、空操作数、完整日志或整体兼容性。未涉及 FFI/unsafe/依赖；不影响 §6.4 对象。
