# RESOURCE computed-empty versus absent selection (FAST)

## Scope and conclusion

This record covers the public #1047 items 2/3 as carried into PR #1097, and the distinct computed-empty, present-empty-header, and genuinely absent TX-label controls. The participating Designer's author-side paired measurements at production checkpoint `0686cdfd9f64a177818408142600e461aa019d22` report 17/17 ordered configurations agreeing with the installed unmodified v3.0.17 observations, including phase returns, message/logdata snapshots, count and direct predicate witnesses, and later phase/final unselected reads. See `evidence/REPORT-COMBINED.md` and its raw/normalized data. This is finite author evidence, not independent verification or a universal compatibility claim.

The original public item 1 fence is retained and hashed separately; items 2/3 were supplied as prose, not historical exact rule/input bytes. The retained fruit examples are reconstructed synthetic inputs, not falsely described as historical byte-for-byte reproduction. Cross-run inode continuity is unavailable; exact bytes/hashes and within-run physical-file stability are recorded. Native AFTER observations reuse the original unmodified native BEFORE run; they were not rerun. All these limitations remain material.

## Reproduce and artifacts

`evidence/` contains source-built clients, shared physical rules/inputs and their hashes, raw ordered observations and build logs, normalized results, assertions, source versions, endpoint provenance, and reproduction instructions. The archive SHA-256 is `3f11d5735af575528e5372efa766a48bc1e28209383a1ea3608a5e6a071e238d`. Start with `evidence/REPORT-COMBINED.md` and `evidence/REPRODUCE.md`; consult `REPORT-BEFORE.md` for the public-comment fence hash and exact reconstruction disclosures.

Author-side reported checks: C++17 client compilation; locked Rust build, including separate `RUSTFLAGS=-D warnings`; paired behavior comparison and 27/27 Rust assertions. The independent Reviewer separately ran `cargo test -p modsec --test resource_binding_action --locked` at this exact production head (29 passed). Workspace, Clippy, formatting, coverage, official/CRS suites, and §6.4 safety checks were not performed as part of this evidence.

## Implementation/regression boundary

The production implementation is limited to interpreting absent valid TX labels as empty during `initcol` RESOURCE macro selection and preserving explicit typed empty-key selection semantics. It does not globally substitute empty for missing variables, relax unrelated `MissingVariable` errors, or change `setrsc`/empty operands. Existing shared `resource_binding_action` regression coverage distinguishes absent, computed-empty, and named selection and covers ordered write/read behavior. No project-authored `unsafe` or FFI object was changed by this PR; no §6.4 object is affected.

---

# RESOURCE 计算为空与缺失选择（快速迭代）

## 范围与结论

本记录覆盖公开 #1047 条目 2/3（PR #1097）以及计算为空、空请求头和真正缺失 TX 标签的独立对照。参与设计者在生产检查点 `0686cdfd9f64a177818408142600e461aa019d22` 的作者侧配对测量报告称，17/17 个有序配置与未修改 v3.0.17 的观测一致，涵盖阶段返回、消息/logdata 快照、计数与直接谓词见证、后续阶段及最终未选择读取。详见 `evidence/REPORT-COMBINED.md` 和原始/规范化数据。这是有限范围的作者证据，不是独立验证，也不代表普遍兼容。

原始公开条目 1 的代码围栏及哈希单独保留；条目 2/3 仅以文字描述提供，并无历史规则/输入字节。保存的果实标签示例是重建的合成输入，不声称与历史字节完全一致。跨运行 inode 连续性不可得；记录了精确字节/哈希及单次运行内物理文件稳定性。AFTER 阶段复用了原始未修改 native BEFORE 观测，并未重新运行 native。以上限制均须保留。

## 复现与工件

`evidence/` 保存源码构建客户端、共享物理规则/输入及哈希、原始有序观测和构建日志、规范化结果、断言、源码版本、端点来源和复现说明。归档 SHA-256 为 `3f11d5735af575528e5372efa766a48bc1e28209383a1ea3608a5e6a071e238d`。从 `evidence/REPORT-COMBINED.md` 与 `evidence/REPRODUCE.md` 开始；公开评论围栏哈希及重建披露见 `REPORT-BEFORE.md`。

作者报告的检查：C++17 客户端编译；锁定 Rust 构建（另有 `RUSTFLAGS=-D warnings`）；配对行为比较及 27/27 Rust 断言。独立 Reviewer 在该生产端点另运行 `cargo test -p modsec --test resource_binding_action --locked`（29 项通过）。本证据未运行 workspace、Clippy、格式、覆盖率、官方/CRS 套件或 §6.4 安全专项。

## 实现/回归边界

生产实现仅在 `initcol` RESOURCE 宏选择时将有效但缺失的 TX 标签解释为空，并保留显式类型化空键的选择语义。不全局将缺失变量替换为空，不放宽其他 `MissingVariable` 错误，不修改 `setrsc`/空操作数。既有共享 `resource_binding_action` 回归区分缺失、计算为空及命名选择，并覆盖有序读写。此 PR 未更改项目自有 `unsafe` 或 FFI 对象，因此不影响 §6.4 对象。
