# Unbound persistent member assignments

Ordinary rules can assign unbound SESSION members and GLOBAL members, expand
member names once (for example, `setvar:SESSION.%{TX.key}=pear`), set an omitted
value to one, delete members, and apply decimal-prefix relative updates.
Readback is available through member macros, TX assignment from member macros,
and literal named SESSION/GLOBAL predicates. Chain writes are visible to the
next member and survive a later member miss.

Unbound SESSION storage uses a distinct internal namespace in the ruleset's
shared in-memory collection store. Reusing a ruleset preserves these members
across transactions; independently loaded rulesets are isolated unless the
host explicitly shares collection backing state. TX remains transaction-local.
No disk persistence or session identifier binding is added.

This is partial compatibility, not full SESSION support: setsid, keyed SESSION
namespaces, SESSION enumeration/count/regex selection, non-UTF-8 member names,
and SecWebAppId isolation remain outside this change. Empty destinations retain
their existing typed error. Relative operations use native signed 32-bit
decimal-prefix conversion; invalid/out-of-range inputs become zero. Arithmetic
overflow returns `StateError::Collection(CollectionError::NumericOverflow)`
instead of executing an undefined native signed-overflow path. Store failures
retain their structured cause via `Error::source`.

Reproduction and raw observations:
`verification/gaps/evidence/T-2859/run.sh`. This uses only isolated synthetic
fruit values and pristine v3.0.17 public APIs. The Gap record remains open for
independent verification and the explicitly unsupported scope.
