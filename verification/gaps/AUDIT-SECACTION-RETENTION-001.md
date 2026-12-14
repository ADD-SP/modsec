# AUDIT-SECACTION-RETENTION-001: audit actions also control message retention

- **Category:** Semantic difference / regression-risk investigation.
- **Status:** Implementation regression added; native public-runtime comparison
  remains pending.
- **Found at:** `adafb9617b71b119ac3d380b77b03cd65b3f2228`.
- **Scope:** `auditlog` and `noauditlog` effects on unconditional `SecAction`
  message retention and ordered `nolog` interactions. No claim about an audit
  log sink is made.

## Evidence

Official v3.0.17 source at
`/opt/modsecurity-3.0.17/src/actions/audit_log.cc` sets both
`m_noAuditLog = false` and `m_saveMessage = true`; `no_audit_log.cc` sets
`m_noAuditLog = true` and `m_saveMessage = false`. This source evidence
contradicts treating audit policy as independent from retained messages, but is
not a host-visible runtime comparison. The installed runtime could not be
compiled against in this environment: `pkg-config --modversion libmodsecurity`
reports that `libmodsecurity.pc` is unavailable. Runtime verification remains
open; do not infer it from the Rust regression.

## Regression and action-order matrix

`crates/modsec/tests/rule_messages.rs::secaction_audit_policy_controls_message_retention_in_action_order`
uses synthetic ordinary fruit messages in public Engine rules. It checks the
same transaction's explicit `auditlog` (retained, metadata true), explicit
`noauditlog` (not retained), repeated `auditlog,noauditlog,auditlog` (last
action retains, metadata true), `nolog,auditlog` (retained), and phase-5
`noauditlog` (not retained). Since `nolog` is itself ordered, the control is
not an independence assertion: an audit action later in source order can
restore retention. The test also checks post-logging retention. Argument
errors are covered separately with valid multiline controls.

The formerly reported native experiment observed an explicit `auditlog`
record only; it did not control `noauditlog` on the same synthetic inputs and
therefore cannot establish independent retention behavior or action order.
No native runtime result for that matrix is currently available. No CRS fixture
was modified or executed.

## Closure

Keep open until an independent controlled native v3.0.17 runtime probe
compares identical benign inputs and action order against the public Engine
regression. Preserve both raw outputs and exact command. Fix and independently
retest any observed divergence before closing.
