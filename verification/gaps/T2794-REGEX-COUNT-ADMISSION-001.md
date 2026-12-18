# T2794-REGEX-COUNT-ADMISSION-001

- Category: missing functionality; status OPEN.
- Observed SHA: `18c88b7a2ca25d455ef21c3a206d0034df72f23b`.
- Still present: `5cf826b22107fda98f9e21ec43ff78c44e3c20e3`.
- Native accepts `SecRule &ARGS "@rx ." ...`; Rust rejects with collection count
  supports numeric and ordinary string operators. This is distinct from the
  bare+appended regex per-success TX.count semantics fixed in the related gap.
- Minimized source and raw results: `verification/appended-args-semantics/minimal/
  count-admission.*`; original 12 family/phase/query/form configurations and
  commands: same evidence directory inputs/, before/, after/, README.md.
- Root cause: count operator admission restriction, reproducible without update.
- Task: T-2794 discovered; explicitly excluded from delivered repair, left open.
- Independent verification and implementation/regression: HELD.
