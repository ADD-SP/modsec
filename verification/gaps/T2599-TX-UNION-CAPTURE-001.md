# T2599-TX-UNION-CAPTURE-001

- Category: semantic difference; status: implemented, independent verification pending (open).
- Source: public #1241 comment 7823159030; integrated discovery SHA
  d2d5e8b7f6d48d39554e160c28b7046f833666dc.
- Reproduced baseline: 6e371ff253010e67ac61b2b23f8cb6279dc41599.
- Ordinary positive TX literal and name-pattern unions with distinct regex captures
  expose the first capture alongside final matched metadata and later assignments.
- Expected native 3.0.17: quince|quince; Rust baseline: quince|apricot.
- Inputs, raw before/native/fixed outputs, commands, versions and bilingual scope:
  verification/tx-union-capture/. Exact public reduced input: public-minimal.conf.
- Root cause: first successful capture retained independently of candidate replay.
  Fix stores owned captures per successful ordinary TX-union candidate and publishes
  them at existing assignment replay and final retained-message boundaries.
- Task T-2599. Permanent grouped regressions:
  label_semantics::tx_union_capture::{ordinary_union_captures_follow_candidates_and_survive_later_phases,
  public_minimal_union_publishes_final_capture_without_assignments}.
- Controls: literal/pattern/mixed unions, reversal, duplicates, singleton, distinct
  nonmatches, missing targets, subsequent independent capture, phase 2/5 saved
  effects and POST/GET/POST isolation. Shared replay scheduling is unchanged.
- Related T2581-001 covers admission, not this capture defect. #1245 selection
  admission and concurrent form/header-name work are not modified.
- No chain/multiMatch/negated/mixed-query capture compatibility claim.
- Fix revision and independent review/safety conclusions: PR receipts; not closed.
