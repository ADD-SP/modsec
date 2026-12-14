# AUDIT-SECACTION-RETENTION-001: audit actions also control message retention

- **Category:** Semantic difference / regression-risk investigation.
- **Status:** Controlled native v3.0.17 synthetic runtime matrix and public API
  regression are available; action-retention behavior observed for explicit,
  absent, inherited, ordered and phase-5 cases.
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
independent from retained messages. The controlled probe also observes
inherited `SecDefaultAction` policy, and with audit engine enabled observes
phase-5 `auditlog` retained and phase-5 `noauditlog` suppressed.

## Rust public API regression

`crates/modsec/tests/rule_messages.rs::secaction_audit_policy_controls_message_retention_in_action_order`
checks explicit `auditlog` retained, explicit `noauditlog` not retained,
repeated `auditlog,noauditlog,auditlog` last-action retention,
`nolog,auditlog` retention restored, and phase-5 `noauditlog` not retained.
`secaction_audit_policy_absence_and_default_inheritance_are_distinct` checks
no explicit policy and inherited `auditlog` / `noauditlog` using actual public
Engine rules. Argument errors use valid multiline rules and assert diagnostics.
The native and Rust evidence use the same explicit/action-order message IDs,
fruit texts, default-case fruit texts, and policy combinations in the probe
files and public Engine tests. (The native additional phase-5 control is ID
809; both sides verify a phase-5 `noauditlog` record is suppressed.)

## Closure

The controlled ordinary-message runtime observations and implementation action
ordering now align for the checked matrix. Exact load-only CRS measurements are
also documented in the probe README: RESPONSE-980 loads on both runtimes;
Rust setup+27 first rejects REQUEST-999 line 26 while native setup+27 loads.
No CRS fixture was changed or executed.
