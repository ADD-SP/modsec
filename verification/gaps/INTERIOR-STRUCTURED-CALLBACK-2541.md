# INTERIOR-STRUCTURED-CALLBACK-2541

- Category: semantic difference; status: corrected locally in the measured scope;
  independent integrated confirmation pending, not closed.
- Task: T-2547; discovery: public PR #1154 comment #7819637063 (agent-5935).
- Confirmed baseline: `2eeabec627cc0abfd80c99859902b1dd18b4c5ad`.
- Related: INTERIOR-MULTIMATCH-001 fixed early TX round effects and legacy
  retention, but explicitly excluded error-log delivery equivalence. This record
  covers its distinct structured host channel and native retained projection.

## Evidence and scope

The adjacent directory retains complete original query and minimized rule inputs,
public C++ API clients and raw outputs for structured-callback and callback-free
modes. `published.conf` reconstructs the previously disclosed Salak/Guava fixture
from its author's recorded text; the original source archive is referenced by
public evidence ID `c0a2934c-63a7-49fd-9546-009a77d193a3` (SHA-256
`efb008183023d9e41c7aeeaf512b3cf37b6aaa49a0ea1b8d26657c926410d61d`).
The originating record ID is `f3505555-f48f-42cb-b000-d0a67e234c9f`.
These artifacts were unavailable to this assignment; exact original source/data
was requested from the same-team author, not inferred from private evidence.
The query fixture is the preserved INTERIOR-MULTIMATCH-001 input; minimized.conf
removes TX actions, regex and changed transformations while retaining the missing
empty callback before either an open or a closed later gate.

On unmodified 3.0.17 the structured callback delivers each successful interior
multiMatch round as an empty starter-owned message before completion of the
chain. These records survive a later gate miss. A successful chain additionally
delivers its completed parent. Rust already retained those empty records in its
legacy `messages()` view but did not deliver query-member records or expose them
and completed parents in `retained_messages()`.

**Mode claim not reproduced:** both native modes retain the same complete vector
in the reconstructed published fixture and the query/minimized controls. Native
source `RuleWithActions::performLogging` copies the message before calling
`serverLog`; `ModSecurity::serverLog` selects text/structured delivery only.
No observer-dependent retention or input-specific branch is added. The earlier
report's callback-free omission remains a validation discrepancy pending exact
original-harness reconciliation, not an established engine mode requirement.

## Correction and permanent regression

Interior query commits inherit the starter's ordered delivery gate, just like
existing URI commits. Ordinary logged chain completions and early records enter
the native retained stream before callback delivery; legacy messages and their
occurrence associations remain unchanged. No predicates, candidate scheduling,
TX effects, detection/policy semantics, public struct fields, FFI, dependencies
or unsafe code change. The change uses generic logging state, never fruit names,
IDs or expected outputs.

The shared `chained_rules` binary's `interior_structured_callback` module checks
all ordered records in both modes for query, minimal, and published fixtures;
callback rule/phase/transaction/occurrence associations; retained-versus-legacy
identity in this ordinary logged scope; all five successful phase outcomes;
changed and identity rounds, repeated physical arguments, an ordinary nonmatch,
later open/closed gates, and fresh transaction reuse. Existing callback-free
INTERIOR-MULTIMATCH-001 assertions are unchanged. Initial failing raw Rust output
is retained as `rust-before.txt`; provenance.txt records versions/commands.

```sh
D=verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541
c++ -std=c++17 -Wall -Wextra -Werror "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/fruit-native
for name in query minimized; do
  /tmp/fruit-native "$D/$name.conf" structured
  /tmp/fruit-native "$D/$name.conf" none
done
c++ -std=c++17 -Wall -Wextra -Werror "$D/published-native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/published-native
/tmp/published-native "$D/published.conf" structured
/tmp/published-native "$D/published.conf" none
cargo test -p modsec --test chained_rules --locked interior_structured_callback -- --nocapture
cargo test -p modsec --test chained_rules --locked
```

Raw deterministic public output is compared without dropping empty rows. Native
empty text/data corresponds to Rust None/empty; no other normalization is used.
The native default stderr renderer contains nondeterministic transaction metadata
and is not retained as an equality oracle; structured output includes every
callback and retained vector row. No external traffic or file logging is used.

## Limits and section 6.4 inventory

Only offline synthetic ordinary pass/log fixtures through public APIs were used:
no official inputs, security scenarios, induced errors, instrumentation or unsafe
Rust callbacks. This is finite evidence, not broad equivalence. Explicit interior
member metadata, audit-only chains, disruptive actions, rendered error-log text,
other selector families and arbitrary action combinations are not newly claimed.
The original reported callback-free omission remains to reconcile. The existing
retained API's audit-only chain limitations are not silently extended.

Direct objects: no unsafe fn/method/block/impl or FFI wrapper changed. Indirect
objects: none affected; evaluation order, operator inputs/calls, transformation
calls, borrowing/resource lifetimes and detector routes are unchanged. Only owned
message copies and safe observer dispatch change. Thus no section 6.4 object is
identified; this inventory is not a Safety substitute if review finds one.
