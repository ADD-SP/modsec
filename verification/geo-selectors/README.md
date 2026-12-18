# Configured GEO collection slice (T-2796; follow-up to merged T-2793/#1343)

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

## Acceptance evidence and revision accounting

Carried implementation/evidence head: `4b515bc06816eba0705885f24038189ec1acca2b`.
Job `job-0000000000004829` succeeded at that exact revision (exit 0).
Immutable raw archive `geo-selector-acceptance-4b515bc.tar.gz`:
`785f1869-caf2-456e-b191-cf81757a6721`, SHA-256
`aad8a691eb8a31657eb4e06c10686466bdc77698d7ec95755811e61ebdc04be3`.
Status artifact: `421c5fb6-bf68-4586-9fd2-279a83ca8235`.
It contains affected label tests (158), library tests (328), §2.1/phase1 tests
(121), both configured and selector native/Rust replays, nightly fmt,
affected all-target Clippy with `-D warnings`, and affected coverage (11 GEO
tests). All passed. Filtered coverage reports total line coverage 20.17%; this
is the narrow GEO run, not a final project-wide coverage or safety assertion.

That job also passed an isolated locked offline workspace build with sccache
disabled and a fresh target directory. It preserved inherited Cargo settings
and the warmed target. Offline registry use is not itself a vendored build.
A supplemental T-2796 job runs the workspace tests and an explicitly vendored,
locked, offline clean build; its exact revision/results are attached to the PR.
These supplemental results must be checked before merge. Documentation-only
updates following 4b515bc do not change the tested Rust code or paired inputs.
No author measurement substitutes for independent review or dedicated Safety.

## Mainline reconciliation for PR #1347

Merged mainline f2487b672b79874205ccfd4354fa2d1fdec50e63 (which includes
567fca9aa59797254ee27236ddd4697360a8ccb3). Two textual conflicts were additive:
the GEO test tail now retains both the configured selector identity regression
and mainline's two unconfigured count regressions; the structured Gap retains
both the T-2796 selector follow-up and T-2778 count extension. Automatic merges
in compile/evaluate preserve mainline count dispatch and phase-two argument
pattern handling alongside this branch's GEO snapshot/identity route.

The §6.4 inventory above remains applicable: no unsafe implementation,
contract, dependency, ABI, or ownership change was made in resolution.
Mainline's unconfigured count route reaches existing lookup without a database;
configured selector paths still indirectly exercise lookup, Drop, Send and
Sync. Mainline argument pattern handling retains its existing regex wrapper
contracts. Safety must reassess this reconciled head, not infer clearance
from the previous head. Pattern/count GEO collection targets remain HELD;
the separately documented unconfigured header/TX count slice is not such a
collection selector and does not close that remainder.

Previous supplemental job job-0000000000004831 passed workspace tests and a
clean vendored locked offline build at 1f7b431527c3dd3cf3b7e60f26be1cda527179ca.
Archive: 54f72b82-79c6-43f7-8b31-21bcee3c3d54; status:
3c1c5d0e-28e3-4777-a545-e33671819965. These are historical, not exact-head
reconciliation evidence. The new job's commands, raw results and exact SHA
will be attached to PR #1347 before readiness.
