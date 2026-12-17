# INTERIOR-STRUCTURED-CALLBACK-2541

- Category: semantic difference; status: closed for the recorded ordinary structured-channel scope.
  Independent integrated confirmation and permanent-regression evidence are indexed below.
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
These archives were unavailable to this assignment. The author subsequently
published the exact original clients, minimized/full input and historical raw
outputs in #7819947228 and #7819955304. See the reconciliation below; no
private/archive evidence was accessed.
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
report's callback-free omission is contradicted by its now-published raw
outputs: retained vectors are identical in both modes. Only the explicit
callback lines differ. This is not an established engine mode requirement.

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
The original callback-free omission claim is excluded by the published raw
evidence and reproduced original harness; no mode-specific retention change is
warranted. The existing
retained API's audit-only chain limitations are not silently extended.

Direct objects: no unsafe fn/method/block/impl or FFI wrapper changed. Indirect
objects: none affected; evaluation order, operator inputs/calls, transformation
calls, borrowing/resource lifetimes and detector routes are unchanged. Only owned
message copies and safe observer dispatch change. Thus no section 6.4 object is
identified; this inventory is not a Safety substitute if review finds one.

## Original public evidence reconciliation (2026-12-17)

At Rust head `db56b319b243f4776e1bf5e19d707a6c5fd468a1`, retrieved only
public #1154 comments #7819947228/#7819955304. `original-full.conf` preserves
the original ordinary full fixture for provenance only; it was not newly run
and unrelated collection-order differences are not attributed to this fix.
`original-minimal.conf` is byte-identical to our reconstructed `published.conf`.
The verbatim original C++ clients and historical minimal mode outputs are
retained alongside new `original-minimal-{none,structured}.out`. Both original
clients were compiled against unmodified 3.0.17 and their new stdout matches
the respective historical stdout byte for byte. Removing **only** callback
delivery lines from structured output yields the entire callback-free output,
including every empty retained row, phase snapshot and fresh transaction.
Thus the opening prose's mode claim is not supported by its own raw output;
the public raw observations agree with this PR's mode-independent retention.
The separately disclosed 12-row projection in #7819955304 concerns missing
Rust empty records across two runs/two retained phase snapshots plus callbacks,
not a native callback-free retention difference. No projection is used to
claim full equality here. Earlier reconstruction remains labeled as such.

```sh
D=verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541
for mode in native callback-native; do
  c++ -std=c++17 -Wall -Wextra -Werror "$D/original-$mode.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/original-$mode
done
/tmp/original-native "$D/original-minimal.conf" > /tmp/original-none.out
/tmp/original-callback-native "$D/original-minimal.conf" > /tmp/original-structured.out
cmp "$D/historical-minimal-none.out" /tmp/original-none.out
cmp "$D/historical-minimal-structured.out" /tmp/original-structured.out
```

Both comparisons passed. Runtime/version/archive provenance is unchanged from
`provenance.txt`. These are author functional checks, not independent integrated
confirmation. Existing grouped Rust regression already tests this exact input
in both modes; no assertion or production change is needed.

## Public-evidence disposition (T-2582, 2026-12-17)

**Closed only for the recorded finite scope.** Fix [#1227](https://github.com/ADD-SP/modsec/pull/1227) is merged at PR head `8d604bc94f7f7741d5cc2c5ecbe43177e65f098c`.
Independent integrated [receipt 7820582525](https://github.com/ADD-SP/modsec/pull/1227#issuecomment-7820582525) measures main `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`, not this documentation revision or a historical PR-head rerun.

The original minimal interior stream agrees in both registration modes: two empty records, then interior / 2|yes. The public receipt corrects the callback-dependent-retention prose claim; it does not erase the original observations. Its wider matrix is 28 equal / 30 different, not 58 passes. Terminal cases 1–2 and standalone case 3 remain separately associated below; they are not attributed to this fix.

Permanent grouped regression `chained_rules::interior_structured_callback` and its assertions are documented in the original tracked record and public PR. Independent [review 6399747367](https://github.com/ADD-SP/modsec/pull/1227#pullrequestreview-6399747367) records regression assessment/checks; it is distinct from the integrated comparison. Original inputs, reductions, both observations, commands, versions and limits stay in their existing tracked locations above. The public integrated receipt indexes its immutable raw-output/source evidence; T-2582 did not open those artifacts or execute clients/tests. No evidence is relabeled as a new measurement.

Earlier pending-status statements describe author-time history and are superseded only by this scoped disposition. Excluded families and broader compatibility remain unverified, not passed or closed by implication. See the bilingual [layered compatibility note](../../docs/ordinary-delivery-compatibility.md) for cross-record scope and evidence IDs.
