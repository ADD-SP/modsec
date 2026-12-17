# FORM-VALUE-PATTERN-CAPTURE-001

- Category: semantic discrepancy. Status: fix implemented; OPEN pending independent
  integrated confirmation. Task T-2597. Discovery public PR #1247 comment 7823170581,
  integrated SHA d2d5e8b7f6d48d39554e160c28b7046f833666dc.
- Author reproduction baseline: 6e371ff253010e67ac61b2b23f8cb6279dc41599.
- Scope: ordinary positive standalone ARGS_POST value slash-pattern capture,
  per-candidate adjacent TX writes, derived readback/logdata, final TX capture.
- Minimal rule/input: `verification/form-value-pattern/capture.conf`, transaction 0
  `plum=pear&plum=peach&prune=plum`. Native trail `[pear][peach]`, final TX.1
  `peach`; baseline Rust `[pear][pear]`, final TX.1 `pear`. Both continue.
- Root: pattern selection did not refresh each successful candidate's capture;
  stored snapshots therefore shared the first capture subject. Ordinary pattern
  TX effects also bypassed paired candidate-major scheduling. Literal POST
  eligibility and order differ, so extending literal reversal would be incorrect.
- Repair: retain per-hit capture/subject pairs, replay adjacent TX assignments
  in measured first-seen member groups preserving physical occurrence order,
  publish the matching snapshot before expansion, preserve final group capture
  even without assignments. Concrete identity repair is a separate root below.
- Dedup: distinct from FORM-NAME-PATTERN-CAPTURE-REPLAY-001 (name values, not
  ARGS_POST values); no claim of regression introduction time. Distinct from
  FORM-VALUE-PATTERN-IDENTITY-001, which reproduces without capture.
- Evidence: `verification/form-value-pattern/{before,after}/`, configs, native.cpp,
  client.rs, reproduce.sh, README.md. Baseline raw outputs retained unchanged.
- Permanent tests: request_fields::form_value_pattern (three individually selectable
  tests). Literal, singleton, interleaved, adjacent, multiple selected keys,
  capture-only, combined metadata controls, empty/nonmatching and fresh clients.
- Fix first checkpoint: 38a5ba15b8cb7db6364dadffc74fbcd1bad88c16.
- Required independent review and integrated §5.1 receipts are not author evidence;
  this record is not closed by matching self-tests.
