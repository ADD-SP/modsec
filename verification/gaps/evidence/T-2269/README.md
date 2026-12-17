# T-2269 — embedded CR in a terminal following word

## Scope and implementation

This increment is limited to the existing generated `SecRule` terminal-tag suffix production. It admits an EOF-only, ASCII alphanumeric suffix word on the following physical line when that word contains one or more CR bytes between alphanumeric runs. It does not admit a missing word, arbitrary control bytes, multiword declarations, or a following rule; the existing semantic terminal-open-tag gate is unchanged. Sibling-include semantics (item 3) and declaration-shaped suffixes (item 2) are explicitly out of scope. No §6.4 objects are affected: this is safe Rust, with no FFI, `unsafe`, dependency, or production libmodsecurity changes.

## Regression coverage

The permanent additions are in existing shared targets: `rule_origin` and its `following_cr_word_prototype` module, and `modsec`'s `source_map` unit tests. They assert the exact retained tag bytes and subsequent pass/log transaction observations for LF/CRLF with zero/one final terminator; source spans; direct text, file, file Include, and memory-root Include paths using shared fixture bytes; physical origins; valid closed-tag next-rule order; and malformed follow-on controls. Existing `memory_include` tests remain unchanged and pass. Public discussion comment 7799799147 on PR #1060 was read in full through the end of discussion. Its ordinary fruit-label CR witness is distinct from this following-line word; this increment does not claim to fix that separate same-line form.

## Author checks on current production checkpoint

The production grammar implementation checkpoint is `f2f30860f3f467aa699f970ce3d281e2bee7c6fa`; the current PR head with permanent source-span and boundary regressions/evidence is `790b5037dc807edddf6e20a5fd328ab04828db85`. Commands and outcomes are tracked separately:

- `cargo test --locked -p modsec --test rule_origin --test memory_include`: 28 + 9 passed, 0 failed.
- `cargo test --locked -p modsec --lib source_map::tests::following_embedded_cr_word_preserves_physical_spans`: 1 passed.
- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib`: passed.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.

The `prototype/` subdirectory preserves the Designer's source-only prototype archive content, raw logs, patches and report, including its attempted/failing checks and exact checkpoint provenance. It is author-support evidence, not independent review or independent BEFORE/AFTER evidence. Designer comparison of the production checkpoint is separately requested; no new native comparison is claimed here. Physical scratch inode continuity across turns was not preserved. No archived executable is used.

## 中文范围说明

本增量仅扩展现有生成式 `SecRule` 终止 tag 后缀语法：允许位于下一物理行、仅在 EOF 有效的 ASCII 字母数字尾部词在字母数字片段之间包含 CR 字节。不会接受缺失词、任意控制字节、多词声明或后续规则；原有终止未闭合 tag 的语义门槛保持不变。兄弟 Include 语义（item 3）及声明形后缀（item 2）不在范围内。未影响 §6.4 对象：仅安全 Rust，无 FFI、`unsafe`、依赖或生产 libmodsecurity 变更。

永久回归位于共享 `rule_origin` 和 `modsec` source-map 单元测试目标中，核对 LF/CRLF、零/一个最终终止符、精确 tag 字节、后续事务观测、源跨度、text/file/Include 路径、物理来源、合法闭合 tag 后续规则顺序及畸形后缀控制。最终 PR head `790b5037dc807edddf6e20a5fd328ab04828db85` 上 targeted rule_origin/memory_include 共 37 项通过，source-span 单元用例 1 项通过；稳定锁定库构建（`-D warnings`）、全目标 Clippy（`-D warnings`）和 nightly fmt 检查均通过。PR #1060 的公开讨论评论 7799799147 已完整读取至讨论末尾；其中普通水果标签 CR 见证与本次“下一物理行的词”不同，本增量不声称修复该独立形式。

Designer 原型源码、尝试过的命令日志、补丁及报告保存在 `prototype/`，属于作者辅助证据，不是独立审查或独立 BEFORE/AFTER 证据。针对当前生产检查点的 Designer 对照已单独请求；此处不声称新的 native 对照。跨轮次临时 inode 连续性未保留，且未使用归档可执行文件。
