# ORDINARY-ACTION-DIAG-001

- Category: user-facing diagnostic information gap.
- Status: partially improved; independent review/reverification pending.
- Found at: 6fb0fd28dc78ca1c6f2b098913a84cd269dc5297.
- Scope: ordinary synthetic standalone passive pass/log SecAction and SecRule,
  explicit in-memory source labels, malformed IDs and missing action values.
- Task: T-2482.
- Evidence/minimal inputs/raw outputs/commands/environment:
  [ordinary-load-diagnostics](../ordinary-load-diagnostics/README.md)
  ([中文](../ordinary-load-diagnostics/README.zh-CN.md)).
- Root cause: compilation discarded the generated action parser's typed error
  and offset; Display omitted the incomplete action identity. Invalid ID integer
  conversion similarly discarded its underlying typed cause.
- Fix: preserve typed parser/conversion causes and source chain; diagnostic-only
  generated prefix recovery names incomplete actions. No acceptance or action
  changes. Permanent regression: rule_origin::ordinary_action_diagnostics.
- Exclusion: for a complete invalid-ID list, native's "Expecting an action" and
  Rust's "invalid id" denote the same rejection cause; labels agree.
- Residual A (primary-cause ordering, not closed): mixed invalid initial ID and
  later missing value yields initial ID rejection natively, later whole-list
  syntax failure in Rust. Repro: id:pear,phase:,pass,log.
- Residual B (syntax acceptance, not closed): native accepts the final missing
  msg value with otherwise valid actions; Rust rejects.
  Repro: id:71001,phase:1,pass,log,msg:.
  Native public metadata readback is the next step before changing semantics.
- Both residuals retain complete inputs/results in the permanent clients.
  They are not classified as passing or conflated with incidental wording.
- Verification limits: author observations only, no transaction execution,
  official originals, random verification, file-based loading or instrumentation.
