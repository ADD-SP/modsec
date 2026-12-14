# Compatibility gaps

This directory records reproducible behavior differences by stable identifier.
Evidence artifacts retain full raw inputs and results; this index distinguishes
engine behavior from verification-adapter faults.

- [VERIF-UNIT-REPLAY-FRAMING](VERIF-UNIT-REPLAY-FRAMING.md): replay wire framing
  fault identified on merged #113; corrected follow-up is awaiting independent confirmation.
- [VERIF-UTF8-FIXTURE-001](VERIF-UTF8-FIXTURE-001.md): five official
  `validateUtf8Encoding` fixture assertion discrepancies on #127; unresolved
  fixture/adapter/reference cause, not an established engine difference.
