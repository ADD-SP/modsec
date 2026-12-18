# Ordinary named member macros (T-2860)

Author evidence on baseline `24d73d9730f3d96bb6293a319bbc9e3005220505`,
not independent verification or Gap closure. Local inert garden data only.
Public #1376 T2843 ledger identifies partially observed macro/logdata behavior;
this narrower reproduction uses public APIs without the REG adapter, native
source changes, instrumentation, persistence, distinct actions or external traffic.

`garden.conf` is the complete shared input. Both clients reuse its ruleset over
36 independent GET transactions: six query inputs crossed with six cookie
headers. Raw observations retain URI, cookie, TX copy, current retained message,
logdata and a later-rule readback. No normalization except omitting native's
version banner for comparison. Native integer header return and Rust success
are displayed as 1 only on actual successful calls. Scope does not cover the
entire logging surface, phase lifecycle or general compatibility.

Baseline observations: `RULE.msg` already correctly expands empty in retained
logdata and to the literal declaration in TX assignment. Both ARGS delimiters
already resolve a single member. For repeated keys native chooses the last
case-insensitive member: Rust retained colon ARGS incorrectly chooses first,
while dot ARGS and assignment already choose last. Native selected cookie
macros also choose last; Rust selects first in both logdata and assignment.
The empty last duplicate is significant and must not fall back to an older value.

Sources and raw baseline observations are adjacent; `versions.txt` binds the
initial code, lock and installed reference archive. `invalid-assignment.conf`
preserves the initial invalid multi-equals fixture (both rejected); it is a fault
control, not an engine counterexample. No official fixture was edited.

Reproduction commands (repository root):

```sh
g++ -std=c++17 verification/ordinary-member-macros/native.cpp -o /tmp/t2860-native $(pkg-config --cflags --libs modsecurity)
cargo build -p modsec --locked --example ordinary_member_macros
/tmp/t2860-native verification/ordinary-member-macros/garden.conf
 target/debug/examples/ordinary_member_macros verification/ordinary-member-macros/garden.conf
```

No dependencies/lockfile or unsafe/FFI Rust code changed by these probes. The
standalone C++ client calls the installed unmodified reference library. Native
callbacks discard the server log; retained native records and TX values are
read directly, not synthesized from expectations.

## Repair and scope

The implementation removes the separate retained colon-ARGS first-value branch,
so both delimiters use the established named argument resolver (including source
priority and byte preservation). Selected cookie text macros choose the last
resolved value, without changing rule-target enumeration or counts. Existing
self-test expectation `peach|peach` for duplicate cookies is corrected to
`plum|plum` from this pristine native counterexample, not weakened or removed.
No official test or expectation changes. RULE metadata behavior is unchanged.

`garden.rust-after.out` matches the reference projection over all 36 transactions;
`cookie-colon.conf` and its paired outputs repeat the same 36 using colon cookie
selectors, with equal projections. These are author results only. Gap candidates
`T2860-LOGDATA-ARGS-DUPLICATE-001` and `T2860-COOKIE-MACRO-DUPLICATE-001` remain open
pending independent integrated verification. The first failed error-path self-test
assumed empty member rejection occurred during loading; inspection and rerun
confirmed the established typed runtime InvalidMacro stage, now asserted exactly.
No engine policy was broadened to make that test pass.

§6.2: no direct, transitive, build or development dependency/lockfile changes.
§6.4: no new/changed unsafe functions, blocks, impls or FFI. The changed paths
use safe named `RequestVariables` resolution. Named ARGS resolution is filtered
borrowed argument slices; named cookie resolution is safe byte parsing. Neither
requires the collection-order native helper used by some bare collections.
Existing XML/PCRE/libinjection/clock FFI contracts and ownership are unchanged;
those unrelated paths are not newly introduced by this repair. Safety scope
must still be independently checked at the published head.

`bash verification/ordinary-member-macros/reproduce.sh /tmp/t2860-replay`
rebuilds both clients and checks 72 projected transactions against separately
specified literal known answers, preserving raw outputs. Deliberately wrong
selected-value and missing-frame controls must be unequal; the invalid assignment
must be rejected by both loaders. This is a narrow temporary comparison program,
not a general official-test adapter, random verifier or full §5.3 comparator.

Local affected regressions on source revision `d4904c057537857f0fef873ec3c2b3bd391ae20b`:
`cargo test -p modsec --test ordinary_macro_setvars --test message_logging --locked`
passed 122 and 295 tests. The first targeted run before correcting the new test's
error-stage assumption failed one new test; after correcting that assumption,
`cargo test -p modsec --test ordinary_macro_setvars --locked named_member_projection`
ran and passed both intended tests. Existing malformed/unknown typed errors are
preserved. These commands used inherited Cargo flags and the warmed target.
