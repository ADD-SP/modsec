# Compatibility gaps

This directory records reproducible behavior differences by stable identifier.
Evidence artifacts retain full raw inputs and results; this index distinguishes
engine behavior from verification-adapter faults.

- [VERIF-UNIT-REPLAY-FRAMING](VERIF-UNIT-REPLAY-FRAMING.md): replay wire framing
  fault identified on merged #113; corrected follow-up is awaiting independent confirmation.
- [SETVAR-HEADER-DUPLICATE-001](SETVAR-HEADER-DUPLICATE-001.md): native macro lookup selects the last matching duplicate header; fix and independent re-verification pending.
