# GEO-LOOKUP-PROFILE-001

- Category: missing functionality; partial implementation, **OPEN**.
- Task: T-2778. Baseline: `41cff9b5cf085e21558c2c60fd06121aecac5431`.
- Implementation: `1f647ec64` (full implementation/evidence revisions in PR history).
- Independent confirmation: pending; not closed by author measurements.
- Permanent regressions: `label_semantics::geo_lookup` (four tests).
- Evidence: `verification/geo-profile/`; reproduction: `bash verification/geo-profile/reproduce.sh`.

## Original counterexample and root cause

`baseline.conf` is the minimal counterexample: native v3.0.17 accepts the
parameterless `@geoLookup` rule without a database; Rust baseline rejects it
(`baseline.stdout`: `load=0`, generated using the existing `constant_tail`
example in a clean baseline checkout). No input is an address or hostname used
for resolution. The baseline compiler lacks the built-in operator mapping.

Native `src/parser/seclang-parser.yy` guards the operator and directive on
`WITH_GEOIP` OR `WITH_MAXMIND`. Contrary to a no-component build assumption,
the supplied installed profile enables **both** GeoIP 1.6.12 and MaxMind 1.12.2.
`SecGeoLookupDb` on `/dev/null` reports both enabled backends, with native open
failures. A missing path is rejected during resource location first. Both
unchanged official local database fixtures load in separate fresh processes.
These are load measurements only, not geolocation verdicts.

With neither database configured, native `Utils::GeoLookup::lookup` returns
false before interpreting the target. Therefore arbitrary byte candidates
(including empty, NUL and non-UTF-8), ordinary negation and absent-candidate
selection remain meaningful without any geolocation data. The implementation
adds a distinct operator variant across existing candidate evaluators. It does
not alias the public scanner spelling to a regex or implement a fake database.
Normal rule actions, chaining and later phase TX readback use the existing engine.

## Measured scope

`paired-native.raw` and `paired-rust.raw` match on five loaded rules and twenty
transactions: positive/negated/case-varied lookup, literal positive/negative
`streq` controls, three byte values and one absent header. Output records load,
phase return, intervention and status. Native return 1 corresponds to a Rust
successful processing result. No IDs, times or addresses are normalized.
`investigate.raw` preserves native scanner diagnostics for nonempty/tab tails
and separate-process directive loading; native stderr is retained independently.

`SecGeoLookupDb` is recognized but produces typed `Unsupported`, not ignored
configuration and not an invented native error. In particular valid local
fixtures accepted by native are still unsupported by Rust: **this gap stays
open**. Database-backed evaluation, GeoIP/MaxMind field population, cross-load
native singleton behavior, successful/failed reloads, backend selection, all
count-target combinations, database-specific diagnostics, debug/audit-log
parity and builds with only one/no backend remain **HELD**. Native tail scanner
behavior is recorded but not implemented; nonempty space-separated tails are
explicitly unsupported. Tab-delimited tails remain outside this slice.
No complete profile equivalence or complete §5.3 result coverage is claimed.

## Reproduction and engineering constraints

`metadata.txt` records exact tool versions, hashes, backend configure flags and
only allowlisted non-sensitive Cargo flag metadata. `reproduce.sh` verifies the
Appendix A archive and compares relevant native files and fixture databases to
the unmodified archive before calling the installed public API. No native source
patch, instrumentation, generated database, traffic, external data, DNS lookup,
live IP or personal data is used. Native loaded-database clients never evaluate
any target. Unconfigured evaluation runs first in a separate fresh process.

Baseline reproduction: in a clean checkout at the baseline SHA, run
`cargo run -p modsec --offline --locked --example constant_tail -- /tmp/geo-baseline.conf`
with `baseline.conf` copied to that path. The first clean image attempt lacked
`json-event-parser` offline; copying the existing local Cargo registry (archive
SHA-256 `735a52a47c51ac70cd42c0d0e7be546f9efbd1612226a613a6c3f9fc6e742ca5`)
resolved it without network access. Raw successful baseline stdout/stderr are saved.

§6.2: no dependency, lockfile, feature or build dependency changes. Native
optional libraries are evidence-only; production never links libmodsecurity or
new geolocation libraries.

§6.4 direct and indirect inventory: **empty**. No unsafe function/method/block,
unsafe impl, FFI wrapper, native resource lifetime or invariant changes. The
new safe enum branch returns false and cannot reach a DB/FFI path; all DB
configuration is rejected. Existing regex/detector/XML/audit wrappers and their
contracts remain unchanged and no additional calls reach them via this branch.
The separate C++ evidence clients call public native APIs and are not linked
into Rust. This does not clear existing project unsafe objects or future DB work.

## T-2793 partial configured-backend extension (still OPEN)

Task T-2793 builds on published T-2778 SHA
3f9fc89caaaa7349be41f100e784c448d04382c5. Production implementation:
2de1bb17d580646a1876d7b576c5c9597b9ca3f7. Earlier statements above about all
configuration being unsupported and empty unsafe inventory describe T-2778 only;
they are superseded for this extension by verification/geo-configured/README.md.

Root cause: there was no native database owner/lookup path or GEO field storage.
A bounded libmaxminddb shim now opens a real snapshotted local database and
resolves numeric addresses into transaction-private fields. No fake database or
fixture-specific production logic. Literal GEO members and message macros are
wired through ordinary evaluation. Permanent regression module now has ten
tests, including private snapshot lifetime and concurrent/scoped-thread use.

New minimal distinguishing input: SecGeoLookupDb with the supplied unmodified
GeoIP2-City-Test.mmdb, followed by @geoLookup on REQUEST_HEADERS:X-Address.
Header 200.249.12.31 produces BR/Recife and subsequent GEO:COUNTRY_CODE denial
409 on native and current Rust. Baseline T-2778 rejects at configuration.
Full input, six transaction outcomes, seven fields, versions/hashes, raw stderr,
commands and positive/negative controls: verification/geo-configured/.
Native legacy GeoIP and even ordinary text fallback can load while Rust
rejects; these remain explicit backend/fallback gaps, not compatibility.
Independent functional/safety confirmation and full acceptance job are HELD
until attached results. Remaining scope from the extension README stays OPEN;
author tests do not close this record.

## Whole/literal-excluded GEO follow-up (T-2796, still OPEN)

Baseline 9ac685cef531f5b176e28b3e06e025da645c9d83 rejects whole and excluded
GEO at compile time; lower-case literal target matched identity is noncanonical.
Root: overrestrictive target guard and scalar keyless candidate projection.
Implementation 165cd1cf0de2b5890c5cb7be2ad771a4b2d93b3e admits whole/literal
exclusions, snapshots keys and values, and projects canonical GEO field labels.
Evidence: verification/geo-selectors/ (seven paired selectors × six independent
fixture transactions, native v3.0.17; all stdout pairs match). Permanent
regression: label_semantics::geo_lookup::configured_whole_and_excluded_geo_targets_preserve_member_identity.
Independent confirmation pending. Pattern/count, multi-hit ordering, all macro
contexts, nonempty tails, legacy backend and complete debug/audit compatibility
remain HELD/open. No complete-profile compatibility claim.

T-2796 carries implementation/evidence head
4b515bc06816eba0705885f24038189ec1acca2b unchanged from the follow-up work
prepared after merged #1343. Author acceptance job job-0000000000004829 passed;
raw artifact 785f1869-caf2-456e-b191-cf81757a6721 and status artifact
421c5fb6-bf68-4586-9fd2-279a83ca8235 are preserved. See the selector README for
commands, measured coverage and supplemental workspace/vendored checks.
Independent confirmation remains pending; this is not a closure record.
## T-2778 count-candidate extension (OPEN)

Baseline e79a2ffbb59b33fe2499cb3796f915af124154cd rejects single header/TX
count @geoLookup at count-specific whitelists. Native v3.0.17 accepts and treats
even zero count as one candidate. Fix admits the existing operator and routes
transformed count bytes to TransactionState::lookup_geo with error propagation;
normal negation/selection semantics are retained. New permanent tests are the
two count tests in label_semantics::geo_lookup. Exact raw baseline/current
results, commands, 28 loads/112 bounded single-selector comparisons, exclusions,
design and full direct/indirect unsafe inventory: verification/geo-profile/COUNT.md.

PR #1333 has no remaining delta: integrated via #1343, whose configured support
supersedes old unconfigured-only limitations. Counts here are unconfigured
only; configured counts, other families, debug/audit, optional builds and tails
remain HELD. Mixed/two-count unions are separately preserved as
COUNT-TARGET-UNION-001; no closure or compatibility claim beyond measured scope.
Independent functional/Safety confirmation remains HELD.

## T-2805 ordinary GEO pattern/count extension (OPEN)

Baseline `44ccd12406e7d321eedbd58e27714ca4a108b81d` rejects native-accepted
pattern/count GEO selectors. Safe compiled GEO selection now shares ordinary
candidate evaluation, freezes fields per selector, uses the existing GNU
anchored-dictionary order and canonical field/count identity, and replays each
successful TX action. Native scanner rejections (unquoted pattern pipes,
count/exclusion prefix combinations, empty members) are retained as load errors.
Implementation checkpoints: `1916b9ddb`, `8eefa042f`, `81556edac`.

Evidence and minimized originals: `verification/geo-pattern-count/` (38 inputs,
33 accepted/198 transactions and five rejections, both complete raw outputs,
commands/programs/versions and limitations). Permanent existing integration
module `label_semantics::geo_lookup` now has 17 tests including multihit order,
assignment count, identity, counts including zero, exclusions, combined targets,
prior hit/miss, phase/thread/transaction isolation and error paths.

Independent confirmation and scoped Safety remain pending; this is not a
closure. Earlier pattern/count HELD statements are superseded only for this
measured ordinary scope. Multiple successful lookups/duplicate accumulation,
malformed patterns, backend/reload behavior and other exclusions in the new
README remain open. #1345 ARGS-only metadata coordination is recorded there;
no unrelated backend/reload issue is closed by this work.

## Legacy GeoIP City Rev1 fields (OPEN pending independent confirmation)

The existing configured-backend gap includes a missing local legacy GeoIP City
path. T-3221 REG projection records identify cases whose native configuration
uses `SecGeoLookupDb test-cases/data/geo/GeoIPCity.dat`; the pre-change Rust
result was load rejection, so no public rule evaluation occurred. The REG
projection's expected strings are debug-log assertions and do not, by
themselves, establish transaction behavior for every field.

PR #1557 (related to, but not importing history from, #1548) adds local GeoIP
City Rev1 support for COUNTRY_CODE3, REGION, AREA_CODE and DMA_CODE in addition
to the prior MaxMind-backed fields. No database fixture is vendored. Its
regression uses only Appendix A's installed file at
`/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat`, verifies the
documented SHA-256 before use, and applies ordinary rules to projected fields,
coordinates, an unmapped-address miss, and shared concurrent transactions.
PR head `304b3c859e7856c724668012a94b83e336fc2186` has two independent reviews
and dedicated §6.4 evidence; review/test evidence is scoped and does not claim
full v3.0.17 parity.

The implementation omits zero latitude/longitude, area_code and dma_code
values, matching the nonzero guards in pristine v3.0.17 `geo_lookup.cc`. The
fixture tests nonzero values; an all-zero record was unavailable. Backend
selection when optional components are absent, country-only/other legacy
database variants, unknown-region fallback, malformed records, reload
semantics, and complete public audit/debug output parity remain OPEN/HELD.
This entry records a bounded implementation and evidence, not gap closure.
