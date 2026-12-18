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
