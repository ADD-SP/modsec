# AUDIT-SECACTION-RETENTION-001: audit actions also control message retention

- **Category:** Semantic difference / regression-risk investigation.
- **Status:** Controlled native v3.0.17 synthetic runtime matrix and public API
  regression available; retained gap for unmeasured phase-5/inherited-default
  native variants.
- **Found at:** `adafb9617b71b119ac3d380b77b03cd65b3f2228`.
- **Scope:** `auditlog` and `noauditlog` effects on unconditional `SecAction`
  message retention and ordered `nolog` interactions. No claim about an audit
  log sink is made.

## Native observation

The runnable controlled probe, exact command, synthetic rules and raw callback
and stored-record output are committed under
`verification/gaps/audit-seca-retention-probe/`. With the local native runtime
reported by `pkg-config --modversion modsecurity` as 3.0.17, only IDs 10001,
10003, 10004 and 10006 reached the RuleMessage callback and stored record
list: respectively explicit `auditlog`, repeated
`auditlog,noauditlog,auditlog`, `nolog,auditlog`, and no audit directive.
Explicit `noauditlog` (10002) and trailing `nolog` (10005) were absent.
Callback and stored records agreed. The source-level `m_saveMessage` behavior
is observable here as retention; it does not support treating audit actions as
independent from retained messages. The probe runs a normal synthetic request
through request logging; it does not establish phase-5 or inherited-default
native behavior.

## Rust public API regression

`crates/modsec/tests/rule_messages.rs::secaction_audit_policy_controls_message_retention_in_action_order`
checks explicit `auditlog` retained, explicit `noauditlog` not retained,
repeated `auditlog,noauditlog,auditlog` last-action retention,
`nolog,auditlog` retention restored, and phase-5 `noauditlog` not retained.
`secaction_audit_policy_absence_and_default_inheritance_are_distinct` checks
no explicit policy and inherited `auditlog` / `noauditlog` using actual public
Engine rules. Argument errors use valid multiline rules and assert diagnostics.

## Closure

The controlled ordinary-message runtime observations and implementation action
ordering now align. Keep the phase-5 and inherited-default native variants as
unmeasured scope rather than claiming direct native parity for them. No CRS
fixture was changed or executed.
