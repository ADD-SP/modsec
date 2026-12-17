# Ordinary transaction-local label spelling

Scope: T-2563, FAST phase; public #1154 / comment 7820706153.
Only newly authored inert garden pass/log transactions, through public APIs.
No official-suite inputs, historical captures, persistence, network traffic,
security cases or instrumentation. This is author evidence, not independent QA.

## Observation and design

Baseline: `edc150fff08b023144f65b0ad53e58c794a5eb8b`.
`minimal.conf` is the minimized observable mismatch: assign `tx.Rose=petal`,
then match whole `TX`. Native logdata is `TX:Rose`; baseline Rust is `TX:rose`.
`garden.conf` preserves the first exploratory sequence: ordinary creation,
same-member different-case update, whole selection, lower-case pattern,
upper-case literal lookup and later macro lookup. The original two-GET native
output remains `native.raw.txt`; final client runs POST/GET/POST for all files.

The earliest discrepancy is loss of label spelling during insertion, not later
formatting. Keep case-folded lookup identity separate from first-created display
spelling. A case-only write updates the value without relabeling or moving the
member. Deletion followed by recreation adopts the new spelling. Native hashing
is case-folded too; retain existing bucket-group order. Whole and positive pattern
selection use this same stored-label snapshot. Literal selectors still report the
selector spelling, and literal/macro lookups remain ASCII-case-insensitive.

Native `src/collection/backend/in_memory-per_process.{h,cc}` uses case-insensitive
hash/equality, updates values without replacing keys, and constructs pattern
`Utils::Regex(var, true)`. Consequently, retaining mixed-case names also requires
native-default caseless pattern compilation; otherwise an existing lower-case
pattern stops selecting the preserved mixed-case member. `intermediate-test.txt`
retains that observed failed intermediate attempt. No operator regex defaults
change. No new dependencies, unsafe blocks, FFI contracts or public API changes.

## Evidence and replay

Versions and source archive checksum: `versions.txt`. Reference is unmodified
installed v3.0.17. No source patches or instrumentation. Client source `native.cpp`
uses only public API, synthetic URI `/garden`, no headers/body or connection.

```sh
c++ -std=c++17 verification/tx-label-spelling/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-label-native
for f in verification/tx-label-spelling/*.conf; do
  /tmp/tx-label-native "$f" > "${f%.conf}.native.raw.txt"
done
cargo run --locked -p modsec --example tx_label_spelling -- \
  verification/tx-label-spelling/*.conf > verification/tx-label-spelling/rust.after.raw.txt
python3 verification/tx-label-spelling/compare.py rust.after.raw.txt
cargo test --locked -p modsec --test label_semantics tx_label_spelling
```

For baseline output run the same public Rust example against baseline production
sources (the example itself is new). `rust.before.raw.txt` retains that run;
`comparison.before.txt` reports 21/22 differing ordered retained-message sequences.
After: 22 configurations / 66 fresh transactions per engine, zero differing
ordered `(rule ID, message, logdata)` sequences. Native load and three URI/header/
logging success returns are checked separately by `compare.py`. Native raw and
Rust raw remain unnormalized. Comparator omits native diagnostic decoration,
source locations and generated unique IDs, not message content or order. It is
fixture-specific, rejects unexpected message formats, missing native loads and
incomplete phases; it is not a general equivalence validator. Rust `Continue` is
not equated to native's integer return, nor to an HTTP status. No interventions
were requested by these pass-only rules.

Permanent grouped tests in `label_semantics::tx_label_spelling` cover creation,
same/different-case update, reversed spelling, deletion/recreation, lowercase
control, bare assignment, relative update, two members, folded-hash collision,
ordered action traces, retained metadata, later lookup and fresh GET isolation.
Invalid host identifiers remain errors; existing selector normal/boundary/error
regressions are retained. Preliminary native load failures from empty assignment
and an unquoted alternation are preserved under `load-attempts`; they are excluded
from the final 22 accepted configurations and all compatibility counts.

Host `readback(TX)` remains a sorted normalized keyed view. Tests deliberately
contrast it with actual whole/pattern rule references rather than treating it as
evidence for native spelling. This work does not implement mixed-family target
composition (#1228), negated-pattern spelling/order, chain/capture/expiry behavior,
rehash beyond the measured reserve, unusual names or persistent collections.
Those remain open/unverified; no full TX compatibility or Gap closure is claimed.

Related Git gaps: T2507-001 (ordering), T2492-001 (retained-context identity),
TX-WHOLE-READBACK-001 (host view), TX-MEMBER-SPELLING-001 (literal compatibility).
Their original evidence remains untouched. New stored-label root cause is tracked
once in `verification/gaps/T2563-TX-STORED-LABEL-001.md`.

## Incremental review controls

Reviews 6400336588 and 6400337064 on
`8670c8cb07727b0972ebf8886a7e310af8e25b2d` requested additional ordering and
case-intent evidence. No production semantic correction was needed:
`bucket` already folds *both* stored display bytes and lookup identity, matching
native `MyHash`; using raw display bytes instead would be incorrect.
The existing Rose/sore collision remains. New `folded-collision-{whole,pattern}`
uses Rose/SoRe with mint interleaved: the actual action order is
`TX:Rose>TX:SoRe>TX:mint`, not raw-byte-hash creation order.

Six additional simple pattern cases distinguish native default matching from
explicit pattern intent. Lowercase rose matches `^ROSE$`; mixed Rose matches
`^rose$`; explicit `(?i:^ROSE$)` matches Rose. Explicit `(?-i:^Rose$)`
matches Rose, whereas `(?-i:^rose$)` does not; lowercase rose does not match
`(?-i:^ROSE$)`. Thus unconditional default caseless compilation agrees with
native while explicit scoped case-sensitive controls still override it.
This is collection-selector behavior only, not an operator default change.

Replay the same client/commands above with these eight named configurations.
Raw native outputs are beside each input; `review.rust.raw.txt` and
`review.comparison.txt` retain this incremental author run. Eight configurations,
24 fresh POST/GET/POST transactions per engine: ordered retained messages and
later-read action paths agree, including absent selection in sensitive misses.
Original 22-case outputs and original failed/intermediate evidence are unchanged.
Permanent tests retain all original assertions and add both collision variants
and six default/explicit-intent controls. These observations do not close any
previously declared open scope or replace independent review.
