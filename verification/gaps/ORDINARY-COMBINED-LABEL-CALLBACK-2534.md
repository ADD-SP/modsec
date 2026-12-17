# ORDINARY-COMBINED-LABEL-CALLBACK-2534

- Category: semantic difference.
- Status: corrected in author scope; independent integrated confirmation pending.
- Discovery: public PR #1215 comment #7818917775 at integrated
  `901da338e7d8ace8532e1ffa60626dd44b8ca4f6`.
- Reproduced baseline: `0f389ba454d4e71585332ee991936ebd42269c55`.
- Minimal input: `verification/ordinary-label-delivery/inputs/p1-nolog-auditlog-bare.conf`.
- Native actual: OPTIONS emits one default text/structured callback and retains
  one record; GET emits/retains none. Engine On, audit engine Off.
- Rust baseline actual: OPTIONS retains one native-compatible record but emits
  zero Observer callbacks; legacy messages remain empty. Phase 2 and literal
  msg/logdata reproduce the omission. Repeated OPTIONS remains independent.
- Root cause: legacy `log=false` skips callbacks even when final ordered
  `delivery_log=true` restored ordinary retention after `nolog,auditlog`.
- Correction: `48aafb5028b4fe02923d979dfc672a3ca9d2146f`; ordinary non-chain delivery
  uses the existing ordered gate before the legacy skip, leaving legacy
  observation and existing log-enabled/chain/disruptive/audit paths unchanged.
- Permanent regressions: `message_logging::ordinary_host_observation::combined_labels`.
- Inputs/commands/limits: `verification/ordinary-label-delivery/README.md`.
- Raw baseline/after and failing regression: artifact
  `0bd645a9-054d-4ba6-8cfe-d7f609282cbf`, SHA256
  `211eeec6ee894fcd5b844ee488e9b4206660db1347529cd62e5f423769473a62`.
- Author AFTER: 24 configurations agree across 96 transactions/192 phase
  snapshots per mode; default text and structured native callbacks separately
  agree with Rust delivery, retained fields/order and transaction isolation.
- Related: ORDINARY-EXPLICIT-CALLBACK-2519 (#1212) is a distinct inverse gate
  omission; its `log,noauditlog`/`noauditlog,log` controls are preserved here.
- No official inputs, instrumentation, audit sinks, actual policy/intervention,
  external traffic, broad compatibility or unsafe-test claims. Remains open
  until independent integrated verification; do not close on author results.
