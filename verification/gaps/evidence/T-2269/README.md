# T-2269 — embedded CR in a terminal following word

## Scope and implementation

This increment is limited to the existing generated `SecRule` terminal-tag suffix production. It admits an EOF-only, ASCII alphanumeric suffix word on the following physical line when that word contains one or more CR bytes between alphanumeric runs. It does not admit a missing word, arbitrary control bytes, multiword declarations, or a following rule; the existing semantic terminal-open-tag gate is unchanged. Sibling-include semantics (item 3) and declaration-shaped suffixes (item 2) are explicitly out of scope. No §6.4 objects are affected: this is safe Rust, with no FFI, `unsafe`, dependency, or production libmodsecurity changes.

## Regression coverage

The permanent additions are in existing shared targets: `rule_origin` and its `following_cr_word` module, and `modsec`'s `source_map` unit tests. They assert the exact retained tag bytes and subsequent pass/log transaction observations for LF/CRLF with zero/one final terminator; source spans; direct text, file, file Include, and memory-root Include paths using shared fixture bytes; physical origins; valid closed-tag next-rule order; and malformed follow-on controls. Existing `memory_include` tests remain unchanged and pass. Public discussion comment 7799799147 on PR #1060 was read in full through the end of discussion. Its ordinary fruit-label CR witness is distinct from this following-line word; this increment does not claim to fix that separate same-line form.

## Author checks on measured production checkpoint

The production grammar implementation checkpoint is `f2f30860f3f467aa699f970ce3d281e2bee7c6fa`; the source/test checkpoint used for listed checks is `790b5037dc807edddf6e20a5fd328ab04828db85`. The evidence/documentation-only checkpoint `b903f85fefdf6e256e40d28beaf18d0a399b71e8` added paired evidence; it is historical and does not identify a published revision. Commands and outcomes are tracked separately:

- `cargo test --locked -p modsec --test rule_origin --test memory_include`: 28 + 9 passed, 0 failed.
- `cargo test --locked -p modsec --lib source_map::tests::following_embedded_cr_word_preserves_physical_spans`: 1 passed.
- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib`: passed.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.

The `prototype/` subdirectory preserves the Designer's source-only prototype archive content, raw logs, patches and report, including its attempted/failing checks and exact checkpoint provenance. It is author-support evidence, not independent review or independent BEFORE/AFTER evidence. The Designer comparison of the production checkpoint is completed and archived below; it is participating-author evidence and reuses prior native measurements. Physical scratch inode continuity across turns was not preserved. No archived executable is used.

## Paired public-API evidence (participating Designer; not independent)

The source-only paired report and full raw/normalized inputs/results are committed as `fruit2269-after.tar.gz` (SHA-256 `dc4af6f2b4c24f7a19a73c5679940e89519eb5a3e6a2f06942afd598184a0d98`). `FINAL-AFTER.md`, `final-summary.tsv`, both public client sources, commands, scoped versions, fixtures/hashes and current Rust observations are available alongside it. Exact Rust measurement endpoint is `f2f30860f3f467aa699f970ce3d281e2bee7c6fa`; the paired native measurements are reused from the fixed integrated public endpoint and were not rerun. The native side was source-built against installed unmodified v3.0.17; no archived executable or tool was run. Both clients used identical shared physical rule files and input sequences. The full report preserves endpoint provenance and the limitation that historical inode continuity was unavailable.

For the participating Designer's finite synthetic comparisons, 104/120 paired records agree; the other 16 are punctuation-suffix admission differences explicitly outside this increment. All 24 assigned following-line CR/public-minimal/altered-label differences agree after the change. Six Rust-only memory-Include improvements remain scoped separately. These counts are not a general compatibility claim or an independent review result.

Public PR #1085 comment 7800853199 was fetched in full from `read_discussion` through `next_offset: null`; its full-body SHA-256 `c5c5679121c0c64ecfad11bd1ba353bda30c85d57350253c5972d448166edd39` exactly matches the committed copy `public-comment-7800853199.md` and the archive's public-comment hash record. The public minimized fixtures from that comment are included in the archive. The task's `minimal-cr-line.conf` is also preserved as a separate 120-byte fixture (`2ca22de872416bff88b6e81193736fea53821c252766a6d7b7cfafe63a880a05`) plus its root file. Its exact bytes are the ordinary fruit SecRule followed by LF and `clem`, CR, `entine`, LF. Publicly unspecified historical host state and original physical inode are unavailable; the fixture is reconstructed from the published source specification and its bytes are verified, not asserted historically identical.

## 中文范围说明

本增量仅扩展现有生成式 `SecRule` 终止 tag 后缀语法：允许位于下一物理行、仅在 EOF 有效的 ASCII 字母数字尾部词在字母数字片段之间包含 CR 字节。不会接受缺失词、任意控制字节、多词声明或后续规则；原有终止未闭合 tag 的语义门槛保持不变。兄弟 Include 语义（item 3）及声明形后缀（item 2）不在范围内。未影响 §6.4 对象：仅安全 Rust，无 FFI、`unsafe`、依赖或生产 libmodsecurity 变更。

永久回归位于共享 `rule_origin` 和 `modsec` source-map 单元测试目标中，核对 LF/CRLF、零/一个最终终止符、精确 tag 字节、后续事务观测、源跨度、text/file/Include 路径、物理来源、合法闭合 tag 后续规则顺序及畸形后缀控制。源/测试检查点 `790b5037dc807edddf6e20a5fd328ab04828db85` 上 targeted rule_origin/memory_include 共 37 项通过，source-span 单元用例 1 项通过；稳定锁定库构建（`-D warnings`）、全目标 Clippy（`-D warnings`）和 nightly fmt 检查均通过。证据/文档提交 `b903f85fefdf6e256e40d28beaf18d0a399b71e8` 增加了配对证据；这是历史证据检查点，不表示已发布版本。PR #1060 的公开讨论评论 7799799147 已完整读取至讨论末尾；其中普通水果标签 CR 见证与本次“下一物理行的词”不同，本增量不声称修复该独立形式。

参与设计者配对报告及原始/规范化数据位于 `fruit2269-after.tar.gz`，文件哈希为 `dc4af6f2b4c24f7a19a73c5679940e89519eb5a3e6a2f06942afd598184a0d98`。精确 Rust 对照端点为 `f2f30860f3f467aa699f970ce3d281e2bee7c6fa`；native 观测复用自固定公共集成端点，没有重新测量。有限配对中 120 条有 104 条一致，16 条标点后缀准入差异明确不在本增量范围；指定的 24 条下一行 CR/公开最小/变体差异均一致。此为参与设计者证据，非独立审查或一般兼容性结论。

PR #1085 评论 7800853199 已通过 `read_discussion` 读取完整正文至 `next_offset: null`。其正文 SHA-256 `c5c5679121c0c64ecfad11bd1ba353bda30c85d57350253c5972d448166edd39` 与 Git 中公开评论副本一致。公开精简夹具位于证据归档；另保存任务指定的 120 字节 `minimal-cr-line.conf`（SHA-256 `2ca22de872416bff88b6e81193736fea53821c252766a6d7b7cfafe63a880a05`）及根文件。历史宿主状态和原物理 inode 未公开、不可取得；仅依据公开规范重建并校验字节，不声称保留了历史文件实体。

Designer 原型源码、尝试过的命令日志、补丁及报告保存在 `prototype/`，属于作者辅助证据，不是独立审查或独立 BEFORE/AFTER 证据。针对生产检查点的 Designer 对照已完成并归档；其 native 测量复用既有原始结果，未重新执行 native。跨轮次临时 inode 连续性未保留，且未使用归档可执行文件。
