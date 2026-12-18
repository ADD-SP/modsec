# AUDIT-JSON-INTERRUPTION-001

- Category: semantic difference (JSON audit serialization)
- Status: fixed locally; independent integrated confirmation outstanding
- Scope: JSON audit record eligibility and `transaction.is_interrupted` for a phase-1 disruptive rule
- Discovery: T-3229, against the task's initial revision `21892333e97cf4e7650ee06d167a4eff78deb6e2`
- Fix revision: pending
- Native source case: `/opt/modsecurity-3.0.17/test/test-cases/regression/auditlog.json#14`
- Prior paired evidence: `verification/modsecurity-regression/evidence/T2843/cases.jsonl`, record for `auditlog.json#14` (native passed; Rust audit assertion failed; HTTP 403 passed both)

## Evidence and root cause

The source's case #14 is explicitly “is_interrupted is true when a disruptive rule blocks the request”; it configures `SecRuleEngine On`, a matching phase-1 `deny`, and expects both HTTP 403 and JSON `"is_interrupted":true`. Case #15 is the distinct DetectionOnly control, expecting HTTP 200 and `"is_interrupted":false`. Case #13 is instead the binary-header audit JSON case; it is not an interruption case. This preserves the original source ordering and corrects the previous informal case-number conflation.

The Rust JSON serializer previously returned no record after request-header intervention, so it could neither expose the native JSON boolean nor produce the selected audit record. The serializer now permits serialization of a finalized record after an enforced intervention and emits true for that transaction state; ordinary/detection-only records remain false. Processing failures and missing finalized records still produce no output.

## Regression and limits

`crates/modsec/tests/audit_harness/json_sections.rs::json_audit_interruption_tracks_enforced_disruption_not_detection_only` covers both enforced denial and DetectionOnly with ordinary local synthetic requests. Targeted command: `cargo test -p modsec --test audit_harness json_audit_interruption_tracks_enforced_disruption_not_detection_only --locked` (passed). The earlier paired T2843 case is evidence of the original discrepancy, not an independent post-fix comparison. No claim is made here about complete REG audit parity or serial/concurrent adapter behavior. No unsafe, FFI, dependency, or production special-case impact.
