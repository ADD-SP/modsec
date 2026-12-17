# FORM-NAME-PATTERN-CAPTURE-REPLAY-001

- Category: semantic discrepancy; status: OPEN, assigned to T-2583 / agent-6155; not fixed in #1239.
- Discovery: PR #1239 mandated ordinary union QA, checkpoint
  0d2916e213786984d45743ead9d31aa78b1af3b9 (parents preserve original #1239
  and latest main e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9).
- Scope: ordinary positive standalone single ARGS_POST_NAMES slash-pattern
  regex capture, repeated per-hit adjacent TX effects, immediate readback,
  retained final capture. No chain/multiMatch/target-update or noncapture change.
- Original failing input and complete rules: verification/header-capture-union/
  first-inputs.tsv and combined.conf. First row: native form >Clover>Dahlia,
  Rust >Dahlia; first full failure artifact
  0a57a18c-6a90-4c73-821e-a35998ed977a,
  SHA-256 38b13d5da97bbf8770b2dbb772c5a4f17442d41dd1a114a465604fe4ddfc75e3.
- Root: form-name pattern final-capture selection existed, but ordinary TX
  capture replay lacked eligibility and dictionary-group paired scheduling.
  This is not a demonstrated regression from #1236; no historical execution
  was done for this new finding.
- Dedup: GARDEN-HEADER-CAPTURE-REPLAY-001 tracks original public #1236 comment
  7821588529, paired header captures, not this form replay eligibility.
  T2255-NAMES-PATTERN-001 tracks GET-name selection/context; QUERY-NAMED-CAPTURE-TX-001
  tracks literal GET value captures; ARGS-QUERY-NAME-PATTERN-001 tracks value
  collection pattern selection. Retain separate because the trigger and root
  differ; do not close or replace those records.
- Separate ownership: T-2583 owns the combined/form pattern repair. Transient
  local production changes in 07ea022dfe02099205390a657461208de9f2123f were
  removed after receipt of Driver's ownership instruction. Not a #1239 fix.
- Permanent pending regression (all assertions preserved, explicitly ignored):
  request_fields::header_capture_replay::latest_main_union_query_form_header_captures_and_mixed_effects.
  Its repeated-form fixture remains a known failure. A separate single-form
  control tests #1239's repeated header/query capture composition without this
  pre-existing failure, using newly measured native expectations.
- Reproduction, raw expected native output, version allowlist, scope/limits and
  actual indirect §6.4 inventory: verification/header-capture-union/.
- Independent review, independent §5.1 confirmation and current-head §6.4 are
  not replaced by author results. Close only after required integrated evidence.
