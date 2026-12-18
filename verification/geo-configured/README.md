# T-2793 configured local geolocation evidence

## Design, baseline and bounded acceptance

Builds on published #1333 / T-2778, SHA
3f9fc89caaaa7349be41f100e784c448d04382c5 (authorized checkout verified),
imported at bfa88d2935933d73ebdc6f4df5481068fafcbf70.
Production/test revision measured here:
2de1bb17d580646a1876d7b576c5c9597b9ca3f7.
The earlier implementation rejected every SecGeoLookupDb as Unsupported;
GEO was not a compiled supported collection. This was missing functionality,
not an unavailable native component: the supplied reference supports both
GeoIP 1.6.12 and libmaxminddb 1.12.2.

This slice opens genuine MaxMind files, performs genuine lookups and exposes
seven native GEO fields. No database simulator, fixed-answer branch, resolver,
network request or personal dataset. Fixture addresses and answers come from
the unchanged official synthetic database. Ordinary literal GEO members and
message macros work. Other GEO selectors explicitly reject in the compiler.

RuleSet owns an Arc<GeoDatabase>; TransactionState owns a clone and independent
field storage. Successful lookup extends only returned fields; a miss leaves
existing fields intact. New transactions start empty. Loading another ruleset
never mutates an older one. Unlike native singleton behavior this is ruleset
scoped, as required by the public lifecycle model; global reload parity stays open.
The Linux C shim snapshots source bytes into an anonymous tmpfile before
MMDB_open(/proc/self/fd/N), so callers can later replace/truncate the source
without invalidating mapped pointers. Native lookups use inet_pton and
MMDB_lookup_sockaddr, not MMDB_lookup_string/getaddrinfo. Result bytes are copied
before returning to callers; coordinates match native six-decimal formatting.
Malformed record data produces a typed transaction error rather than a false hit.
Opening failures retain GeoError through LoadError::source, with path/line context.

## Commands and actual results

- cargo test -p modsec --test label_semantics geo_lookup --offline --locked:
  10 passed, 0 ignored; target-tests.raw. Includes fixture hit, network edge/miss,
  IPv4/IPv6, non-UTF8/NUL, missing/text DB, snapshot mutation, transaction/phase
  isolation, scoped transaction transfer and eight-thread repeated lookup.
- cargo clippy -p modsec --lib --offline --locked -- -D warnings:
  passed; clippy-lib.raw.
- bash verification/geo-configured/reproduce.sh /tmp/geo-configured:
  passed; reproduce.raw plus native/rust-*.raw and *.stderr. Compile commands
  are in the script; source and transaction inputs are printed in each raw file.
  Unmodified installed v3.0.17 public API; no instrumentation.
- Native and Rust MMDB outputs agree exactly: six transactions, phase success,
  intervention/status and all seven field values. Known answer: fixture network
  maps to BR/Brazil/South America/Recife/50040090/-8.051502/-34.874919.
  Negative control 192.0.2.1 is a miss without intervention.
- Both reject missing path. Native accepts legacy GeoIP; Rust rejects it:
  remaining backend gap, NOT compatible. Native also accepts an ordinary text
  file through permissive GeoIP fallback (then prints invalid database type);
  Rust rejects the non-MaxMind file. This is retained as an explicit difference.
- Native quoted directive path rejects (native-quoted.*); Rust rejects too.
  All native probes use fresh processes to avoid singleton cross-load ambiguity.

Full lib/label regressions, phase1 (§2.1), clean uncached locked build, workspace
regressions, affected all-target Clippy, final nightly fmt, repeat paired controls
and llvm-cov are queued through check.sh; until its archived status says otherwise
each is **HELD**, not passed. The job records exact revision/commands and archives
stdout/stderr separately, including failures. Coverage is a targeted measurement,
not a claim to final coverage thresholds or native C coverage.

Ordinary development failures were resolved without reducing assertions:
missing directive-handler continue caused successful opens to fall through to
syntax rejection; adding a cause enlarged LoadError to Clippy's large-error
threshold, resolved by one boxed mutually-exclusive detail-cause enum retaining
existing source/downcast accessors; replay indentation originally differed only
in printed input, corrected to feed identical rule text. No test-specific engine
branches were added.

## Dependency assessment (§3 / §6.2)

No Cargo.toml, Cargo.lock, Rust dependency or feature change. Existing cc builds
the bounded shim. Pure-Rust maxminddb was considered but is absent from the
offline registry, and external fetching is outside this assignment. Mature
system libmaxminddb is already installed for the reference; direct integration
avoids libmodsecurity and implements the real file format. Legacy GeoIP would
add another mutable API/lifetime surface and is intentionally deferred.

New production system dependency: libmaxminddb 1.12.2, Debian 1.12.2-1, Apache-2.0
with BSD compatibility source portions; local provenance/license:
 /usr/share/doc/libmaxminddb-dev/copyright
 /usr/lib/x86_64-linux-gnu/pkgconfig/libmaxminddb.pc
Upstream source URL recorded there: https://maxmind.github.io/libmaxminddb/
Transitive native runtime dependency: libc.so.6 (readelf output in metadata.txt).
No new Rust direct/transitive/build/dev versions to admit under the 336-hour
rule; system version/hashes are fixed in evidence, not a Cargo vendored library.
Offline local package/license metadata checked; no exhaustive current advisory
database was available, and no online vulnerability audit is claimed.
Build requires system development headers/library, Linux procfs and temporary
storage. Current measured target is the supplied Linux GNU image only.
No callbacks into Rust and therefore no Rust unwind across C.

## Complete change-scoped §6.4 inventory (independent reports still HELD)

Direct unsafe FFI declarations (private, documented # Safety):
- crate::geo::modsec_geo_open
- crate::geo::modsec_geo_lookup
- crate::geo::modsec_geo_close

Safe wrappers containing unsafe:
- modsec::GeoDatabase::open: path CString validity, writable status, sole owner.
- modsec::GeoDatabase::lookup: handle/address/result layouts, borrowed native
  UTF8_STRING pointer/length validation by libmaxminddb and immediate copy;
  explicit Rust isize bound.
- <modsec::GeoDatabase as Drop>::drop: close exactly once after all borrows end.

Each unsafe trait implementation separately:
- Send for modsec::GeoDatabase: transfer owned handle and destruction thread.
- Sync for modsec::GeoDatabase: concurrent const native lookups, independent
  stack results, immutable anonymous mapping and last-owner drop.

C objects, covered as part of those wrappers:
- modsec_geo_open: malloc/open/copy/flush/open-map/close cleanup on each result.
- modsec_geo_lookup: numeric sockaddr v4/v6, MMDB result and fixed ABI field
  layout, missing-field/type/error paths, returned pointers borrowing handle.
- modsec_geo_close: MMDB_close then free of successful-open allocation.
- Field/ResultData repr(C), no native struct layout exposed to Rust.

Indirectly affected ownership/call paths:
- Engine::load_impl and its public load/source/include/config entry points,
  repeated directive replacement and failed load cleanup.
- RuleSet::transaction and derived Clone; TransactionState derived Clone,
  lookup_geo and Arc drop/clone; transaction phase evaluation and teardown.
- evaluate::request_headers candidate branches (all supported phases), new
  literal GEO resolution, Transaction::geo_value, macro expansion reads.
- Existing regex::Regex matching/capture paths and detector::detect_sqli /
  detect_xss can consume newly available GEO byte values. Their implementations,
  contracts and native dependency versions are unchanged; no stronger input
  assumptions introduced. Their existing byte-slice safety bounds remain in
  force. Dedicated Safety should assess new reachability as well as new wrapper.

No other project unsafe blocks/impls/FFI objects, signatures, native sources or
invariants change; XML, audit, time and other native wrappers have no changed
resource/input contract. This inventory does not clear pre-existing unsafe
objects globally. Miri cannot execute these actual foreign lookup functions;
native lifecycle/thread/error checks are needed. Author functional tests are
NOT an independent safety report. Every affected object needs Driver-routed
current-head Safety evidence before merge.

## Explicit remaining scope

GEO-LOOKUP-PROFILE-001 remains OPEN. Legacy backend, whole/pattern/excluded/count
GEO, all macro contexts, native singleton/reloads and backend fallback quirks,
hostname resolution (excluded from offline API), unusual operator tails,
full debug/audit/message detail parity, non-Linux builds, comprehensive malformed
record and allocation/I/O fault injection are HELD, not passed/compatible.
