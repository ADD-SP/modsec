# Ordinary GEO patterns and count selectors (T-2805)

Baseline: `44ccd12406e7d321eedbd58e27714ca4a108b81d` (merged #1333/#1343/#1347).
Production implementation checkpoints: `1916b9ddb`, `8eefa042f`, `81556edac`.
Rapid iteration; §2.2 has not been met. This is not a gap closure or complete
GEO profile compatibility claim.

## Design and scope

Compile GEO members once using the existing generated target parser and
NameMatch/PCRE2 byte matcher. Retain one optional private GeoSelector at each
original target index, without changing any other family's dispatch. Reuse the
safe RequestVariables candidate evaluator for whole/literal/pattern/count GEO
and their unions. Counts are always one decimal candidate, even zero. They use
ordinary operators, transformations and negation, not a fixture-specific path.

Freeze transaction fields for each selector. Project the complete MaxMind field
insertion schema through the existing GNU anchored-dictionary policy **before**
filtering; retain physical keys and values together. Last successful GEO
candidate supplies singular match/message context. The existing ordinary TX
action scheduler replays every successful candidate in that order. Safe owned
snapshot bytes remain valid if an operator performs another lookup.

Native identity removal is case-sensitive and distinct from case-insensitive
member lookup. Identical positive/excluded selectors disappear; literal
members ignore nonidentical key exclusions. Whole/pattern members filter named
exclusions, whereas count wrappers do not inherit member-key exclusions.
Counts preserve literal selector case or expose `GEO:regex(pattern)` identity.

Native scanner rejects unquoted pipe-containing patterns; quoted alternatives
are accepted. Both count/exclusion prefix orders and empty members are rejected.
These are deliberate load errors, not silent selector removal.

## Reproduce and evidence

Run `bash verification/geo-pattern-count/reproduce.sh /tmp/geo-pattern-count`.
Both retained public clients load identical complete rules and use the unchanged
local official synthetic MMDB fixture; the script verifies its archive bytes,
Appendix A archive SHA-256, native public runtime version and relevant pristine
source files. No official source/input/expectation is modified. No instrumentation,
network traffic, external lookup or live location data is used. Native clients
run in fresh processes. A known successful fixture hit is followed by a numeric
miss in the same transaction; later-phase selectors read retained fields.
Other independent transactions are fixture misses, with seven host field
readbacks. Native phase returns map Rust Ok to 1; no other stdout normalization.

`cases.tsv` contains 38 selector/operand/operator inputs: 33 accepted (198
transactions) and five rejected loads. `paired/` retains complete stdout and
stderr for both sides; all stdout pairs match. Observations include loading,
request-header and request-body returns, intervention/status, singular message,
TX name/value/assignment count, and seven host-visible GEO fields. The matrix
covers normal/inline-case patterns, quoted alternatives, whole/pattern/literal
exclusions, count zero/nonzero/unknown, combined count/value targets, multi-hit
field and two-count action replay. Known-answer checks require successful
canonical CITY identity, seven-field count, regex count identity, a miss and a
rejected load, so an all-load-only/all-nonmatch/faulty replay cannot pass.
Complete debug/audit logs, capture permutations and all action/macro kinds are
not claimed by these observations. Raw native stderr is preserved without
asserting byte-identical time/transaction IDs or engine wording.

`baseline-{pattern,count}.raw` and stderr are independent baseline public Rust
runs in a scratch checkout, whose verified SHA is `baseline-sha`. Both reject
native-accepted selectors. The client was copied from checkpoint `45e3ab22e0e38556030fd94a9dcab6fae6046d4c`
into that unchanged baseline. Commands:

```
cargo run -q -p modsec --example geo_pattern_count_profile --offline --locked -- crates/modsec/tests/fixtures/geo-city.mmdb GEO:/CITY/ Recife
cargo run -q -p modsec --example geo_pattern_count_profile --offline --locked -- crates/modsec/tests/fixtures/geo-city.mmdb '&GEO' 7
```

`originals/` retains distinguishing development observations, not final results:
case 4 native unquoted-pipe rejection vs Rust acceptance (initial implementation
checkpoint `45e3ab22`); case 29 two-count singular identity (same checkpoint);
case 35 multi-field dictionary order (`8eefa042`); action-count original (uncommitted
ordering extension of `8eefa042` before replay fix, native 2 vs Rust 1). Full
rules are embedded in every raw file. Permanent regressions live in the existing
`label_semantics::geo_lookup` module, now 17 tests; `target-tests.raw` is the
successful focused run. No standalone test binary was added.

`acceptance.sh` retains exact targeted commands and independently records build,
normal/boundary/error tests, existing label/lib/§2.1 regressions, doctests,
example, nightly fmt, affected all-target Clippy, previous GEO replays, scoped
coverage and an isolated uncached locked offline affected build. Results must
be read from the job artifacts; script presence is not a passing result.
Metadata includes tool/backend versions, native configuration, source/fixture
hashes, linked libraries and inherited Cargo target flags. No workspace test run
is duplicated or claimed. Focused coverage is not final project coverage.

## Exclusions and coordination

The broader GEO-LOOKUP-PROFILE-001 remains OPEN. Legacy GeoIP/fallback selection,
reload/global singleton behavior, optional backend builds, multiple successful
lookups/duplicate accumulation, malformed name-pattern execution, operator
tails, arbitrary cross-family count unions, all macro/action/capture contexts,
complete debug/audit parity and other platforms remain outside this slice.
The implementation does not special-case test IDs, fixture paths or results.
The selected dictionary policy is the existing GNU image policy, not a portable
C++ ABI promise. Only the existing seven MaxMind fields are represented.

Coordinated with #1345 author agent-6705: appended ARGS-only metadata indices and
argument pattern defaults are disjoint; the canonical GEO identity arm remains
intact. TargetFilter T-2806 coordinates candidate-loop filters separately.
No edits to either peer's feature or shared metadata are required here.

## Full §6.2 and §6.4 inventory

§6.2: no direct, transitive, build or dev dependency is introduced/upgraded;
Cargo.lock, features and build.rs are unchanged. Existing pinned pcre2/pcre2-sys
and libmaxminddb 1.12.2 admission/source/license records remain applicable in
crates/modsec/DEPENDENCIES.md and verification/geo-configured/README.md. This
change adds no production linkage to libmodsecurity (native reference client
only). No new version therefore needs an age/advisory/license admission review.

§6.4 direct new/modified unsafe fn, unsafe method, unsafe block or unsafe impl:
**none**. All production changes are safe Rust, including private name matching,
count projection, ordering and scheduler gating. No public API, FFI ABI, native
shim, caller obligation, resource ownership or concurrency invariant changes.

Indirect affected project-owned objects (scoped independent Safety required):

- `modsec::geo::GeoDatabase::open`, `modsec::geo::modsec_geo_open`: configuring a
  ruleset still opens the same private snapshot; no changed lifetime/contract.
- `modsec::geo::GeoDatabase::lookup`, `modsec::geo::modsec_geo_lookup`: newly
  accepted selectors can feed bounded snapshot/count/transformed bytes into
  ordinary `@geoLookup`; stack result, pointer-size validation and copy-out
  are unchanged. Only numeric address parsing can reach native lookup.
- `<modsec::geo::GeoDatabase as Drop>::drop`, `modsec::geo::modsec_geo_close`:
  snapshots do not retain native pointers or outlive the immutable handle.
- `unsafe impl Send for modsec::geo::GeoDatabase`, `unsafe impl Sync for
  modsec::geo::GeoDatabase`: ruleset sharing and transaction thread transfer
  remain possible through these new safe candidate routes. No global state.
- `modsec::detector::detect_sqli`, `modsec::detector::modsec_detect_sqli`,
  `modsec::detector::detect_xss`, `modsec::detector::modsec_detect_xss`: generic
  operator dispatch accepts new GEO/count candidates; slice extent, empty-byte
  substitution, synchronous nonretaining C shim and result classification
  contracts are unchanged.

Native counterparts `modsec_geo_open/lookup/close` (geo_abi.c) and
`modsec_detect_sqli/xss` (detector_abi.c) retain unchanged signatures, resources,
error handling and pinned backend assumptions. New pattern compile/evaluation
reaches existing safe `modsec::regex::Regex::{new,is_match}` / third-party PCRE2
FFI; capture operators also use its existing `captures` route. No project-owned
unsafe resides in regex.rs or collection_order.rs. Other transformation, XML,
audit, logging and extension APIs acquire no changed unsafe contract or native
pointer ownership. There are no additional project-owned unsafe files beyond
geo.rs and detector.rs in this checkout. This inventory is not Safety clearance;
independent current-head evidence and two independent reviews are required.
