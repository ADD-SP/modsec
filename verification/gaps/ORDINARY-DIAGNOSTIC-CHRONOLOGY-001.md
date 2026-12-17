# ORDINARY-DIAGNOSTIC-CHRONOLOGY-001

- Category: semantic difference (diagnostic/delivery timing only).
- Status: bounded repair implemented; independent confirmation pending, not closed.
- Found at: `a22b9436d463fe9cc5e6675b9a810b471bf0cc52`; T-2554.
- Published observation: #1225 comment 7820074512.
- Related: ORDINARY-RULE-INAPPLICABILITY-DEBUG-001; HOST-DEBUG-OBSERVATION-001
  remains open. This separates post-phase replay timing from missing metadata.
- Inputs, fresh before/after raw results, commands, versions, reduction and limits:
  `verification/diagnostic-chronology/` (English/Chinese report).
- Permanent typed grouped regression:
  `message_logging::diagnostic_chronology`.

Minimum: two ordinary pass/log rules; configured tag removal excludes iris;
active neighboring fern matches GET. Native skip/evaluation are visible at the
actual fern callback. Rust baseline delivers fern, then skip/evaluation. POST
and a second GET demonstrate no-match continuation and transaction isolation.
Adding trailing removed lily distinguishes both boundaries.

Root cause: evaluator-collected diagnostic events were replayed only after all
rules and their actual callbacks completed. Repair delivers these same events
at evaluator boundaries using the shared safe writer. It preserves diagnostic
order, level gates and error propagation without replaying actions or delivery.
No rule ID, label, test file or expected output is recognized by production code.

Native evidence pairs header-phase tag removal at level 9; Rust permanent matrix
also covers phases 1–5, ID/message variants, all host levels and log/nolog.
Existing #1225 regressions are unchanged. Full native diagnostics, chains,
control/multimatch/custom actions, connection evaluation and repeated-evaluation
semantics are not closed by this repair. No dependency or §6.4 object changes.
