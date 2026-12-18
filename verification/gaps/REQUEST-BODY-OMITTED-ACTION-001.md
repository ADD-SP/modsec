# REQUEST-BODY-OMITTED-ACTION-001

- Category: semantic difference.
- Status: partial correction; independent verification open.
- Found on: 44ccd12406e7d321eedbd58e27714ca4a108b81d.
- Original/minimized input: SecRuleEngine On; SecRequestBodyLimit 4;
  SecRequestBodyNoFilesLimit 64; omitted SecRequestBodyLimitAction; POST
  with six-byte body a=pear. Full reproducible matrix and raw results:
  ../body-defaults/{native.cpp,native.raw,native.stderr,rust.rs,rust-before.raw,
  rust-before.version,rust-fixed.raw,rust-fixed.version,rust-after.raw,README.md}.
- Native v3.0.17: append succeeds without intervention; retained stream empty;
  phase returns 1 and INBOUND_DATA_ERROR rule runs.
- Baseline Rust: omission resolves to Reject, phase returns
  RequestBodyRejected status 403; phase rules do not run.
- Correction: preserve Unspecified as a third action state; it suppresses the
  inspected oversized body but does not reject or suppress phase rules.
- Permanent regression: request_body_contracts::omitted_limit_action, with
  explicit controls, DetectionOnly, exact/empty/zero/no-files limits, invalid
  action and last-declaration behavior.
- Integration: merged #1335; submit intervention now tests explicit Reject.
  Permanent submitted-action regression covers all three modes/actions and
  empty/exact/oversized chunks, append return, retention and optional phase entry.
- Remaining: complete-body engine Off semantics and processor details are not
  newly reconciled. Effective ctl mode policy is owned by Modes T-2803; scalar
  projection was supplied by #1331. No independent closure is claimed.
- Independent closure: not performed by implementer.
