# ARGS-GET-DISTINCT-ORDER-001

- Category: semantic difference
- Status: fixed in candidate; pending independent integrated confirmation
- Discovery: public #1258 comment 7825042065; observed on 0716afcbc3dc5cb1936efbfbb19b07579fb02b2f
- Reproduced baseline: 42cb23b53892ca5715734881baa3b9bfd7291e75
- Scope: bare ARGS_GET distinct-key order and consequent capture, TX effects and later readback
- Minimal input/rule, raw paired observations, commands, provenance and limits: `verification/query-distinct-order/`
- Native: Mint=marigold,Yarrow=clover,Zinnia=violet selects Yarrow/clover/clover.
- Baseline: same input selects Zinnia/violet/violet.
- Root cause: first-seen-name grouping approximated the native dictionary order; it fails with ordinary distinct names. Use the existing safe selected-GNU dictionary model on all raw source names before filtering.
- Permanent regression: `ordinary_macro_setvars::query_distinct_order` (two paired tests, error-path test); 26 complete transaction inputs per configuration, count boundaries and fresh permutations.
- Distinct from bare ARGS stale capture (T-2628), literal/pattern target work and the already fixed bare ARGS_GET per-candidate stale capture (#1258).
- No universal claim or closure before independent confirmation. Current-head indirect §6.4 report required separately.
- T-2699 follow-up: related pattern manifestations and complete-source projection reuse are tracked separately in T2699-QUERY-PATTERN-SOURCE-ORDER-001; no expansion of this record's independent-confirmation claim.
