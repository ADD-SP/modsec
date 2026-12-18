# Configured GEO collection slice (T-2793 follow-up)

Baseline: 9ac685cef531f5b176e28b3e06e025da645c9d83 (includes merged #1343).
Implementation measured: 165cd1cf0de2b5890c5cb7be2ad771a4b2d93b3e.
Only numeric records in the unchanged official local city fixture are used;
no network, name resolution, real personal data, instrumentation or modified
reference inputs. `metadata.txt` retains versions and hashes.

Design: retain the shared safe RequestVariables evaluator, permit whole GEO and
literal/whole exclusions, and filter its transaction-local fields by the
existing compiled exclusion list. Snapshot keys and values for each selector:
operators can update GEO while evaluating it, so no reference survives into the
mutable transaction. Match identity uses the actual canonical field, not the
selector spelling. Rulesets, backend handles and transaction lifetimes are
unchanged. No new production dependency, Cargo.lock or native ABI change.

Reproduce: `bash verification/geo-selectors/reproduce.sh /tmp/geo-selectors`.
The native client uses the installed unmodified v3.0.17 public API; Rust uses
its public synchronous API. Seven selectors each execute six independent
transactions. Inputs and raw phase/intervention/field/TX readbacks are in each
`native-N.raw` / `rust-N.raw`, stderr retained separately. All seven complete
stdout pairs match. Controls assert Recife/GEO:CITY, a fixture miss and CITY
exclusion suppressing intervention. Native timestamps in stderr are not used
as compatibility claims. Runtime phase success maps Rust Ok to native 1.

Original baseline rejected bare/excluded GEO during compile; literal lower-case
member identity was projected from selector spelling, not the canonical stored
field. The regression permanently tests these roots and nonmatching exclusions,
whole exclusion, unknown fields and independent missing-record transactions.
`cargo test -p modsec --test label_semantics geo_lookup --locked` ran 11 tests,
all passed; raw log is `target-tests.raw`. Full acceptance results are separate.

Remaining HELD: pattern/count selectors, multi-hit iteration/action ordering,
all macro contexts, operator tails, legacy .dat backend, native global reload
behavior, complete debug/audit parity and other platforms. The gap remains OPEN.

## Dependency and safety inventory

§6.2: no added/upgraded direct, transitive, build or development dependency.
The prior libmaxminddb 1.12.2 FFI selection and admission record remain in
`verification/geo-configured/README.md` and crates/modsec/DEPENDENCIES.md.

§6.4 direct changed objects: none (safe Rust compile/evaluation only).
Indirect existing GEO objects needing scoped Safety reassessment for the new
selector route: modsec::geo::GeoDatabase::lookup (its modsec_geo_lookup call,
field pointer conversion), GeoDatabase Send and Sync impls, and Drop (handle
lifetime). GeoDatabase::open and C shim modsec_geo_open/close/lookup contracts,
resource ownership, snapshot and error paths are unchanged. Existing regex
and detector wrappers can be reached by the newly accepted whole collection
through the same bounded byte-candidate operator API; these contracts,
allocation/ownership and concurrency invariants are unchanged. XML/audit FFI
objects have no changed call path or invariant. No safety clearance is claimed
by the author; Driver must route dedicated Safety and independent reviewers.
