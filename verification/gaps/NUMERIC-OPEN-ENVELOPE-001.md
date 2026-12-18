# NUMERIC-OPEN-ENVELOPE-001: open SecAction numeric physical tail

- **Category:** Semantic difference (loader framing).
- **Status:** Author fix and regressions complete; pending independent confirmation.
- **Task:** T-2720, follow-up to T-2716 / PR #1293 and numeric boundary PR #1277.
- **Found at:** bf61480a6a58eea5d512fc8faf834f632f78112b.
- **Tested fix:** e90239181bbcf26587f30616b2f0eb0e53074089.
- **Scope:** Open quoted SecAction ending in bare accuracy/maturity; physical
  continuation through LF/CRLF, comments and apostrophe-free tail statements.
- **Evidence:** `verification/numeric-open-framing/REPORT.md`, fixed complete
  inputs, public clients, before/native/after raw observations and artifact index.
- **Exact counterexample:** `cases/tail-limits-crlf.conf`, 243 bytes, SHA-256
  ec6b98ed76cecf6c23847e22ff917ddd866af05470594778d34fdb09612b9a1a.
- **Expected/native:** accepts one rule; HEAD/GET/HEAD retain apple, log only
  252101 with accuracy INT_MAX, no intervention.
- **Before Rust:** line 3 invalid/unsupported directive syntax.
- **Cause:** Closed-quote statement recognition preceded numeric physical-tail
  lowering, preventing the latter from owning an open envelope.
- **Fix:** Generated PEG recognizes the existing terminal-numeric action path;
  physical lowering and numeric/error validation remain shared and unchanged.
- **Regression:** `rule_origin::numeric_open_framing` (three tests), existing
  message_logging numeric-boundary tests unchanged; 38 public reference pairs.
- **Correction:** Earlier tail-min-crlf claim of two rules/418/pear was a report
  error, not an engine defect. Archived and fresh raw observations agree on
  one rule/no intervention/apple. Exact tail-min input is also retained.
- **Exclusions/held:** See report; independent revalidation pending, all ignored
  upstream checks and the existing query-member gap explicitly not passed.
