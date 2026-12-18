# Unconfigured geoLookup on count candidates

## Design, baseline and measured scope

Baseline: e79a2ffbb59b33fe2499cb3796f915af124154cd (tree equal to main
c407f36611792377eca19a2a558fe100e5eb883f). The previous #1333 slice was
integrated via #1343; it must not be merged separately. Baseline Rust rejects
`SecRule &REQUEST_HEADERS:X-Textile "@geoLookup" "id:277801,phase:1,deny,status:409"`.
The unchanged native accepts. `count-baseline-rust.*` retain the real failed
first replay (stdout load 0, stderr structured compiler error printed by example).

The root cause is a count-specific operator whitelist and missing evaluator
dispatch, not database behavior. Admit GeoLookup into the existing RequestCount
and TxCount conditions and evaluate transformed count bytes with the same
fallible transaction lookup used by ordinary candidates. Do not substitute a
constant false: configured rules and custom transformations still use that path.
Errors propagate using `?`; negation is applied once by the condition. There
are no input/rule-ID/fixture-specific production branches.

`count-native.cpp` and `geo_count_profile.rs` use public APIs and emit raw
load/phase/intervention/status results. Inputs are fully specified in those
sources: three inert header byte values (linen, empty, ff 00 cloth) and absence,
seven operands and six selectors. Native process never configures a database;
no resolver, network, native source patch, invented database or native verdict.

Four **single** count selectors (present/literal absent/regex header, absent TX)
agree on 28 loads and 112 evaluations, including count zero (still a candidate),
negation, case/trailing spaces, positive/negative string and numeric controls.
Native phase return 1 maps to successful Rust processing. No output values are
normalized. This is not complete §5.3 parity: messages/captures/debug/audit,
other count families, configured-count evaluation, build variants with one/no
backend and unusual scanner tails are HELD. Optional-component profile is the
same supplied dual-backend v3.0.17 profile recorded in `metadata.txt`; the
installed native version output is independently retained in `count-native.stderr`.

Union measurements are retained **as differences**, not excluded silently:
target 3 (ordinary + count union) loads natively but Rust rejects; target 4 (two
count union) loads on both, but Rust's `@eq 1` misses for present headers.
All seven operands and four inputs remain in raw results. Union handling is a
separate general selection root cause; see COUNT-TARGET-UNION-001. Neither union
is claimed compatible even when a geoLookup outcome happens to agree.

## Reproduction and controls

Run `bash verification/geo-profile/count-reproduce.sh`. It checks Appendix A
archive hash and native package version, compiles the local client, executes
both real APIs, compares complete raw outputs to checked-in observations,
then compares the explicitly bounded single-selector subset. Known answers
validate present count=1, absent count=0, missing TX negation, positive/negative
lookup. Unlike a uniform-false test, numeric controls distinguish counts.

Compile command, raw rules/bytes, operands, transaction order and result fields
are in the scripts/sources. `metadata.txt` records toolchain/configuration
versions, library hashes and only allowlisted environment metadata. No new
dependency or lockfile changes (§6.2). Existing GeoIP/MaxMind are evidence-only
for this unconfigured comparison; production retains its existing MaxMind
dependency from #1343.

Permanent grouped regressions:
- `geo_lookup::unconfigured_lookup_evaluates_count_candidates_including_zero`
- `geo_lookup::count_lookup_uses_transformations_and_preserves_transaction_reuse`

The first covers nonempty/absent header and TX, regex selection, zero count and
ordinary negation. The second covers transformations, populated TX, chain,
later phase and reuse. Existing malformed/missing database and unsupported-tail
tests remain. An initial author test incorrectly put a disruptive action on a
chain continuation and was rejected; moving it to the chain starter fixed the
test without weakening engine validation. Focused rerun passed. Full checks
are recorded separately by exact revision; queued checks remain HELD.

## Complete change-scoped §6.4 inventory

No unsafe block, declaration, impl, ABI, native source, lifetime contract or
dependency invariant is modified directly. The new count dispatch indirectly
reaches the existing database wrapper (including custom transformation results,
which may be arbitrary bytes); this is **not** an empty inventory.

Affected safe call paths:
- `compile::compile` count operator admission in the Engine loading path;
  immutable RuleSet/TransactionState cloning and transaction teardown.
- `evaluate::request_headers` RequestCount/TxCount branches (all supported
  phases); existing count selection/transformation paths keep identical byte
  contracts, but can now dispatch `TransactionState::lookup_geo`.
- `TransactionState::lookup_geo` and `modsec::GeoDatabase::lookup`.
- GEO state subsequently observed by ordinary rules, macros and
  `Transaction::geo_value`; existing regex/detector transformations and matches
  may consume these values as before, with unchanged arbitrary-byte bounds.

Each indirectly affected unsafe/FFI object:
- `modsec::geo::modsec_geo_lookup` / native `modsec_geo_lookup`, including
  `Field`/`ResultData` repr(C) layout and borrowed native record pointers;
  safe wrapper `modsec::GeoDatabase::lookup`.
- `modsec::geo::modsec_geo_open` / native `modsec_geo_open`, safe wrapper
  `modsec::GeoDatabase::open`: owner creation, immutable snapshot and failure
  cleanup remain unchanged; the owner now serves count dispatch as well.
- `modsec::geo::modsec_geo_close` / native `modsec_geo_close`,
  `<modsec::GeoDatabase as Drop>::drop`: shared owner lifetime/destruction.
- `unsafe impl Send for modsec::GeoDatabase`.
- `unsafe impl Sync for modsec::GeoDatabase`.
- Existing `regex::Regex` matching/capture and `detector::detect_sqli` /
  `detector::detect_xss` wrappers: new count-to-GEO downstream reachability,
  no implementation/contract change. The detailed inventory in
  `verification/geo-configured/README.md` remains applicable to wrapper
  internals; this document identifies the incremental call sites.

No other native/unsafe input/resource invariant changes; XML/audit/time wrappers
have no changed contract or ownership path. Dedicated independent Safety and
second reviewer are requested through Driver for the current published head.
Prior reports and author tests are not current-head Safety clearance.
Miri cannot execute the actual foreign calls; native lifecycle/concurrency/error
tests and clearly stated untested conditions are required. Independent outcomes
remain HELD until reported. This record does not claim global safety.

Publication routing note: Driver retained PR #1333 because Swarm cannot close
the old PR or rebind this task. Its original slice is already in main; only
the count follow-up delta is now proposed. Old reviews/merge decisions do not
apply to the new head. This supersedes the earlier plan to use a separate PR.

For exact downstream byte-consumer method inventory, the unchanged wrappers are
`modsec::regex::Regex::{is_match,is_match_raw,captures,captures_global,captures_iter}`
and `modsec::detector::{detect_sqli,detect_xss}`, including private unsafe
declarations `modsec_detect_sqli`/`modsec_detect_xss`. No new detector invocation
is inserted; later rules may consume the newly populated GEO bytes.
