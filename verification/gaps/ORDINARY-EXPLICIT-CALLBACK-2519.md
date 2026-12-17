# ORDINARY-EXPLICIT-CALLBACK-2519

- Category: semantic difference; status: corrected in author scope; independent integrated confirmation pending.
- Discovery: public PR #1205 comment #7817786614, second residual on
  `664990acaf88887cc9ebf93dfe6aa3e7e1025bff`.
- Reproduced baseline: `0d5f20a27244565e12512e84fd579a746e9b4f8e`.
- Minimal input: `verification/ordinary-explicit-pass/inputs/p1-noaudit.conf`.
  One explicit POST pass message, no inherited default actions.
- Native: default text callback, structured callback and public transaction message
  vector all empty for this match; phase-2 counterpart also empty. Plain-log
  controls emit once on POST; GET/POST/GET keeps state isolated.
- Rust: Observer callback emits once; legacy `messages()` contains the record;
  `retained_messages()` is already empty. Native vector must not be compared to
  legacy `messages()` as though the latter were the native retention channel.
- Root cause: ordinary Observer delivery uses the legacy `log` flag rather than
  the final ordered delivery gate already used by native-compatible retention.
- Evidence: `verification/ordinary-explicit-pass/`, including native public clients,
  exact inputs, raw BEFORE outputs, environment and failing permanent regression.
- Scope/limits: ordinary synthetic unchained pass messages only, phases 1/2,
  default and structured native callbacks separately. No audit APIs/output/sinks,
  instrumentation, security cases, official inputs or external traffic.
- Correction must preserve legacy messages, existing assertions and all audit paths.
  Independent integrated confirmation remains required before closure.

- Correction: `902bb5892cf3fea901ab4edf7339f77bd59c5ad8`; ordinary unchained
  delivery now additionally checks the existing ordered gate. Legacy messages,
  native-compatible retained messages and all audit paths remain unchanged.
- AFTER: all 36 fixed phase snapshots agree for callback/native retention counts;
  structured literal fields agree. Native default callback independently agrees
  with structured callback counts. See evidence/comparison.json and bilingual report.
- Permanent regression: message_logging::ordinary_host_observation::explicit_post.
- Unmeasured adjacent nolog,auditlog callback delivery is not claimed corrected.

- Adjacent ordinary `nolog,auditlog` delivery is tracked separately in
  `ORDINARY-COMBINED-LABEL-CALLBACK-2534.md`; #1212 controls are retained there.
