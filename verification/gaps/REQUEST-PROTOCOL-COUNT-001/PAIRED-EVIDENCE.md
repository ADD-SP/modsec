# Paired reproduction material / 配对复现材料

## English
The full participating-team source-only archive supplied by the Driver is unpacked in `paired/`. Archive SHA-256: `7a2755cbc4e54093cc31dac395ba37b0613f1d5678bdbbdaf4725f05489ea158` (29,168 bytes). See `paired/README.md` for provenance, locked source-build and run commands, public counterexample, shared physical rules/cases, versions, raw ordered results, comparator, measured lifecycle discrepancy, and explicit limitations. The public #992 comment is retained verbatim at `paired/original-public-comment.md`. This is implementation-team evidence, not an independent review or compatibility certification. Historical artifact files are retained unchanged.

The PR regression also now supplies actual newline-delimited valid SecLang around malformed keyed `REQUEST_PROTOCOL` selectors and checks for a selector/count-specific error. The targeted test and complete shared `request_count` binary passed after this correction.

## 中文
Driver 提供的完整实现团队源码归档已解包至 `paired/`。归档 SHA-256 为 `7a2755cbc4e54093cc31dac395ba37b0613f1d5678bdbbdaf4725f05489ea158`（29,168 字节）。`paired/README.md` 记录来源、锁定源码构建与运行命令、公开反例、共享物理规则/用例、版本、有序原始结果、比较器、实测生命周期差异及明确限制。#992 公开评论原文保存在 `paired/original-public-comment.md`。此材料是实现团队证据，不是独立审查或兼容性认证；历史归档内容保持原样。

PR 回归现使用真实换行构造有效 SecLang，再对带键 `REQUEST_PROTOCOL` 选择器检查 selector/count 专项错误。修正后定向测试及完整共享 `request_count` 测试二进制均通过。
