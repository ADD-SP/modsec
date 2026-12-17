# Main integration, 2026-12-17

Author-side ordinary functional evidence, not independent review or Safety.
The production endpoint is `1714e464f7aa3cd5fa71c39fa6eb080cb8cdb6e7`;
subsequent evidence/test-fixture extraction changes no production bytes.

## Three-way resolution

Swarm `merge_base` imported main `76393a0230293fe77e7ef957a8cccc8869681551`
into published author head `af3405065042dc90e98333add83c44ad089d9afa`.
Common ancestor: `304e45ae56d2618214b053646a379a0309986ba7`. Only
`evaluate.rs` conflicted, in two large hunks expanded by main's reindentation.
The exact stage-1 to stage-2 delta was 75 additions, zero deletions. Applied
that diff to stage-3 with `git apply --ignore-space-change --reject`; all four
hunks applied cleanly. Then nightly rustfmt. No unrelated main hunk was
hand-carried. Merge checkpoint `461518d013d84e3d1c7a30e120d23b49d7915bdb`
has both original endpoints as parents.

The next commit shares bare-name context grouping between retained singular
selection and TX replay. A BTreeMap indexes ASCII-folded member bytes; group
vectors preserve first encounter and every physical index, original spelling,
and intra-group order. No external-input unwrap/expect, unsafe or dependency
change. Cost is O(n log n) byte-key comparisons and O(B+n) storage, not a
quadratic scan of distinct groups. The separate safe collection policy model,
GNU constants, supported-width behavior and clean-room provenance remain
unchanged; see `collection-order-model.md` (not a claim of general STL parity).

## Reproduce the new finite comparison

Both clients load the identical physical `fruit.conf`. Transactions are two
identical positive borrowed fruit queries followed by a fresh negative.
The Rust grouped permanent regression additionally asserts TX values and
isolation. Cases combine interleaved case-varied bare names, mixed keyed query
and method, whole TX, chain-starter multiMatch, retained message slots and a
later phase-2 TX/logdata witness. This does not broaden bare-name support to
chains or multiMatch: those are existing independent consumers exercised for
coexistence. No intervention API, instrumentation or external traffic is used.

```sh
D=verification/args-names-effects/integration
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
g++ -std=c++17 "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-native
/tmp/t2393-native "$D/fruit.conf" > "$D/native.out" 2> "$D/native.stderr"
cp "$D/client.rs" crates/modsec/examples/t2393_integration_scratch.rs
cargo run -p modsec --locked --example t2393_integration_scratch -- "$D/fruit.conf" > "$D/rust.out" 2> "$D/rust.stderr"
rm crates/modsec/examples/t2393_integration_scratch.rs
cmp "$D/native.out" "$D/rust.out"
cargo test -p modsec --test request_fields --locked bare_name_integration
```

Result: ordered stdout byte-identical (28 lines); no normalization applied.
Records are cumulative phase snapshots, not distinct event counts. Native
return 1 and Rust Continue map to `continue=1`. IDs, message text and logdata
match, including both starter message slots. The native stderr preserves
original diagnostic timestamps/IDs; these are not compared with Rust's build
stderr. No full error/audit log parity or arbitrary input parity is asserted.

Reference: installed unmodified ModSecurity 3.0.17, runtime identifies Linux
v3.0.17; archive SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Compiler g++ Debian 14.2.0-19; rustc 1.100.1 (20ddd0171), cargo 1.100.1
(3acc79c0c). No official source edits. Historical §5.5 evidence and permanent
regressions remain retained; this coexistence case supplements rather than
relabels their endpoints. Initial standalone rustc client link failed because
the inherited artifact layout is nonstandard; Cargo example invocation above
succeeded. No functional test failure occurred.

## §6.4 inventory and limits

No direct unsafe object is added/modified. The removed header CXX bridge is
still absent. Project-owned unsafe search in `crates/modsec/src` finds only
`detector.rs`. Candidate/order changes can indirectly reach both safe functions
`modsec::detector::detect_sqli` and `modsec::detector::detect_xss`, and their
foreign declarations `modsec::detector::modsec_detect_sqli` and
`modsec::detector::modsec_detect_xss`. All four are current-head assessment
objects, not excluded merely because contracts are unchanged. No unsafe impl
is present. Wrapper lifetime/storage contracts remain unchanged, but changed
reachable subjects/order require independent exact-head Safety; this author
comparison is not a substitute. Driver notified for staffing.

Clean-checkout locked build, targeted normal/boundary/error regressions,
nightly formatting and all-target Clippy are tracked separately in the PR
with exact revision and raw job output. Ordinary scoped checks do not establish
complete compatibility, all schedules, or native failure behavior. Broader
security/adversarial tests and raw unsafe calls are not authorized or run.
