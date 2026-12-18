# UNIT-AUTOMAKE-OCCURRENCE-REPLAY-001

- Category: verification fault / incomplete occurrence replay
- Status: partial; four operator occurrences and native per-entry actual values remain uncovered
- Discovery and measured revision: T-3135 branch based on `d29a4fc8128a0810684e1b00bb9f1bd6bb9af162` (final measured revision is recorded in the task report/PR)
- Scope: the three Automake fixture identities in `verification/official-unit-replay/T-3037-AUTOMAKE-UNIT.md` (4 + 5 + 14 = 23 native assertions)
- Evidence: `verification/official-unit-replay/T-3135-AUTOMAKE-UNIT.md` and `automake-transformations.jsonl`
- Fresh native observation: official executable aggregate 4/4, 5/5, 14/14; native harness supplies no per-entry actual/expected report.
- Fresh Rust observation: 19/19 transformation output assertions pass via public `apply_transformations`; transformation public API does not expose native `ret` assertions.
- Remaining gap: four detectSQLi/detectXSS rows require native `libinjection_override=error`, a test harness fault-injection control without corresponding documented public API; not substituted with ordinary rules and not run through Rust. Their Rust assertions remain uncovered.
- Related holds unchanged: `escapeSeqDecode#5`; prior single indeterminate conversion omission.
- No production engine modifications, fixture edits, assertion weakening, or compatibility-closure claim.
