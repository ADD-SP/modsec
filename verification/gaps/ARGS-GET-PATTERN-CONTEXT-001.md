# ARGS-GET-PATTERN-CONTEXT-001

- Category: semantic difference.
- Status: bounded fix implemented; open pending independent integrated confirmation.
- Scope: ordinary positive standalone phase-1 query-only ARGS/ARGS_GET value patterns.
- Confirmed baseline: `7f5be465f5374f8285b21f6b00ab9a6496327863`.
- Expected: Physical member name and final successful first-seen name-group context.
- Actual before: Pattern selector text and first successful context.
- Root cause: Pattern context was routed through literal keyed identity/context handling.
- Source fix: `c1afc0c04914da0167316afde31e0773b570474a`, T-2614.
- Evidence: [complete shared report](ARGS-PATTERN-CONTEXT-001/README.md),
  [Chinese report](ARGS-PATTERN-CONTEXT-001/README.zh-CN.md), rule/input files,
  native/baseline/fixed public message projections and comparator in that directory.
- Public antecedent: #1255 comment 7824017067 (selection/context), #1256 ordinary pattern control.
- Permanent regressions: `ordinary_macro_setvars::pattern_query_context` (four tests),
  plus the retained `request_count` mixed-case value/count regression.
- Related roots: ARGS-PATTERN-SELECTION-001, ARGS-GET-PATTERN-CONTEXT-001,
  ARGS-PATTERN-CAPTURE-001. They share fixtures, not a presumed common root.
- Limits: no chain, multiMatch, negation, exclusion, update, form or later-phase fix
  is claimed. Existing raw observations and unrelated assertions are retained.

## Earlier keyed-increment discovery (retained provenance)

Discovery SHA: ef0004b1564320407327178b85692397eb3a2b65.
The keyed replay increment recorded six positive differences and four aligned
empty/miss controls before the pattern repair above. Complete original inputs,
observations and commands remain in [the paired matrix](ARGS-LITERAL-REPLAY-001/README.md).
The current bounded repair supersedes the earlier pending-implementation status;
independent integrated confirmation remains outstanding.

中文：字面键修复阶段曾记录六个正例差异和四个一致的空值/未命中对照。
原始输入、观测及命令保留在上述配对矩阵中；上方有界修复取代此前待实现状态，
仍待独立集成复验。本次合并保留既有模式修复与字面键调度的独立作用域。

