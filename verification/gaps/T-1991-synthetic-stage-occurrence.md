# T-1991 — Synthetic wrapper stage occurrence binding

- Category: verification tooling regression; stage mapping.
- Status: scoped correction implemented; self-tested, independent review pending.
- Scope: `verification/reference-regression/synthetic_aggregation.py` wrapper only. Its earlier `source_index` list indexing rejected a valid distinct explicit occurrence despite the shared projector's unique declared stage/transaction identity path.
- Correction: validate caller bindings and nonnegative indices, resolve exactly one declared stage/transaction pair, and invoke the projector in its unique-identity mode. No ordinal guessing or order-only correspondence.
- Evidence: synthetic-only `verification/reference-regression/test_synthetic_aggregation.py`; reproduction and limits in `SYNTHETIC-POSITION-SUMMARY.md` and `.zh-CN.md`. No official/engine/native/data execution claim.
- Closure requires independent review of published head and retaining the KAT as regression.
