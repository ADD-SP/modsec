# PCRE-STATUS-ORDINARY-001: ordinary builtin status access

- Category: missing capability; partial implementation, independent confirmation pending.
- Discovered on: `fe6c832352647d388fe378bfca5f8def82a48df1`.
- Scope: builtin `MSC_PCRE_ERROR` and `MSC_PCRE_LIMITS_EXCEEDED` scalar selectors, counts and macros under ordinary default/explicit configuration, short label matches/misses, transaction reuse and phase changes.
- Counterexample: `SecRule MSC_PCRE_ERROR "@streq 0" "id:74001,phase:1,pass,nolog"` (same for the other scalar). Native accepts, baseline Rust rejects the unknown selector. Complete raw inputs/results and reproduction are in [evidence/pcre-status](evidence/pcre-status/README.md).
- Root cause: builtin name admission, variable resolution and transaction macro state lacked both native initialized markers.
- Implemented: transaction-local independent markers initialized clear; shared resolver contexts and macro expansion project their state as `0`/`1`, count one. Ordinary regex results do not clear or rewrite status. Builtin registration cannot be shadowed. TX members remain distinct.
- Permanent regression: `label_semantics::pcre_status` consumes the same full native configurations and asserts direct selectors, counts, macros, matches/misses, phases and independent transactions. Additional boundary/error coverage checks case folding, keyed/unknown rejection and TX separation.
- Still open: backend error classification/state updates, error logging and post-error phase behavior. No error was forced or exercised. Related broader backend work remains in `PCRE-LIMIT-001.md`; this does not close that Gap.
- Independent confirmation: pending; author measurements do not close this record.
