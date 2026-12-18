# CRS-HOST-MATERIALIZATION-001 — original-stage host inputs unresolved

- Category/status: verification capability missing; **OPEN / HELD**, partially
  connected by T-2789. Not an engine compatibility failure or a closed gap.
- Discovery baseline: `da3a5173b552570f4a17e6f3c827643c5d0917cb`.
- Adapter measured revision: `e46d11523568d0d0cbe72e8df7ea5f7fceb8d156`.
- Backend dependency measured separately, not yet integrated in that revision:
  #1329 `9637f80e555ad6b5784f041b09c22884faa859a2` (authorized T-2767 checkout).
- Input source: CRS image-declared commit
  `af4996c059bb1bdfc269f685b5c816d33027f242`, original
  `REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`, SHA-256
  `b12c087709d7d64b6dbab1ababf71db1ad9693f9b099fdc9f2ec60d3fd0e89cf`.
  Selected ordinary POST `/post`, body `test=value`, test ordinal 3 / stage 0.
  Full original retained; other tests are not executed and remain HELD.

## Root cause and boundary

The source-preserving #1319 reader retains declarations, not effective HTTP
traffic. Local CRS README, `CRS_Tests.py`, `conftest.py`, requirements,
`config.ini` and Docker metadata do not supply a trusted version-matched go-ftw
implementation or backend response generator. They cannot establish absent
field defaults, serialization, inserted headers, connection source values,
response generation, marker/transaction log association or host termination.
No external implementation was fetched and no hooks/services were invoked.
No faithful complete official stage execution is claimed.

The adapter now works for a distinct, explicitly declared **local experiment**:
its binding supplies complete host inputs and describes its provenance; every
present ordinary ASCII source field must agree exactly. No absent value is
filled automatically. This does not verify that caller-supplied evidence is
true or that the host is the official harness. Unknown input/control semantics,
non-ASCII/binary/controls and unresolved complete inputs are HELD. Whole tests
are atomic for stage ordering; omitted tests' cross-test state remains HELD.

## Observations, regression and evidence

Artifact `67dcca80-e259-4fe9-b483-64529be7e052`, SHA-256
`0f1e91095b6cf286baa751539be55d8d77ef2a4d9a15e81b916f1bd70e9b9936`
contains exact versions, commands, unchanged original source, full tagged
reader record, explicit local binding, actual backend MEX1 bytes, both raw
stdout/stderr, phase/intervention/log channels and source receipts/snapshots.
It is explicitly a **dual-checkout exploratory result**, not current integrated
acceptance evidence. Both actual clients returned 0 and emitted all six bound
phases for the selected local-host POST experiment; Rust complete-graph loader
receipts were observed. Neither original expectation nor compatibility was
judged. The supplied local response is not substituted into an official result.

19 source-reader/adapter test methods passed, including normal exact bytes,
missing/conflicting response/fields, stale identities, unknown metadata,
unsupported codec/types, atomic multi-stage order, original ordinary POST
projection, actual paired complete-CRS phases, and malformed binding archival.
Command:

```sh
PYTHONPATH=/opt/tasks/T-2767/verification/crs_offline /opt/venv/bin/python \
  -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v
```

Inherited Cargo settings, Python 3.13.5, pure ruamel.yaml 0.18.6; wheel hash
`57b53ba33def16c4f3d807c0ccbc00f8a6081827e81ba2491691b76882d0c636`.
No official fixture or expected assertion was changed. No new dependency,
Rust or direct unsafe code. Independent clean integrated checks, affected
backend Safety and review remain required; exploratory tests do not replace them.

## Original remaining requirements (integration item completed below); no suite credit

1. Integrate #1329 before publishing code relying on it; repeat affected checks
   on the resulting exact head, including a clean locked build.
2. Provide trusted pinned harness implementation and effective configuration,
   request serialization/default contracts, source connection policy and exact
   upstream/reflect response generation. Preserve original bytes and defaults'
   provenance rather than deducing them from expected rule IDs/status.
3. Establish applicable per-test stage lifecycle/persistence and source-to-log
   marker/transaction associations, then evaluate original assertions separately
   from actual-behavior comparison. Existing backend audit/readback/association
   limits remain HELD.
4. All unbound originals, unsupported fields/tags/control metadata, absent
   complete host records, ordinary GET without known absent-body semantics,
   all other official cases and compatibility remain HELD. Corpus-wide indexing
   in #1319 is not execution. This slice does not satisfy §2.2.

### Second measured local profile (still OPEN)

Adapter `d7df9e850b25a081f9d56ee18341b1b474e24c56`, same authorized
backend `9637f80e555ad6b5784f041b09c22884faa859a2`: the checked-in
`fixtures/local-original-bindings.json` now makes the local conditions
reproducible without a test helper. Original test ordinals 0 and 3 both reached
actual full-CRS loading and all six phases on both implementations, with two
distinct transaction IDs per client and exit codes 0. Source-silent GET body is
explicitly configured empty, not claimed as an upstream default. All specified
fields/ordered headers agree with the unchanged original. Both original
expectations and compatibility are HELD. No other test was dispatched.

Updated raw CLI inputs/results, separate mapping of every original test/stage,
19 passing KAT methods and exact commands are in artifact
`a65a4290-0c49-4065-a065-bded246247a8`, SHA-256
`5de1ac8b9ab285d623095a9c946849d8d4b2a77080c2ef2b3dc07cc7f0f17754`.
This remains dual-checkout evidence, not an integrated or independent check.

## Pre-integration check separation and §6 inventory (updated below)

- Build: backend `cargo build --locked -p modsec-unit-replay --bin
  modsec-explicit-execution` and C++17 `-Wall -Wextra -Werror` passed on the
  recorded T-2767 revision. Adapter Python import/compile and tests passed on
  the recorded adapter revision. No flag overrides or Cargo clean.
- Tests: 19 Python methods include 9 existing reader regressions, 8 mapping
  tests and 2 paired/CLI tests. Both actual producers run only ordinary local
  requests; the original source file is immutable data. §2.1/control regressions
  on integrated head remain pending, not claimed by the above trace check.
- Clean locked environment, nightly fmt and affected all-target Clippy: pending
  the concrete backend integration dependency. No claim of current-head passes.
- §6.2: no added/upgraded dependency or lockfile. Existing hash-locked pure
  ruamel.yaml 0.18.6, MIT, release 2024-02-07 (>336h), Python 3.13.5, stdlib;
  optional native clib absent. No external advisory DB query; no exhaustive
  vulnerability claim. Existing backend dependencies are unchanged.
- Direct §6.4: no new/modified unsafe fn/method/block/impl or FFI declaration;
  Python adapter does not itself dereference native pointers. Existing reader
  still uses only the pinned pure Python composer, no constructors/hooks.
- Indirect project-owned §6.4 objects reached through the execution backend:
  `modsec::detector::detect_sqli`, `modsec::detector::detect_xss`, and their
  `modsec_detect_sqli`/`modsec_detect_xss` C declarations/bridge call boundaries.
  Empty and nonempty slices use unchanged call-duration ownership contracts.
  There are no project-owned unsafe impls in the affected engine source.
- Indirect dependency/native paths: `modsec::regex::Regex::{new,
  new_with_match_limit,new_verify_cc,with_pattern,is_match,is_match_raw,captures,
  captures_global}` and private `cc_capture` use the existing safe pcre2 API;
  dependency-internal PCRE2 allocation/matching/drop remains unchanged.
  `verification/crs_offline/explicit_native.cpp::{main,callback,phase}` retain
  engine/rules until transactions drop, retain byte vectors through API calls,
  borrow callback messages synchronously, iterate retained message associations,
  initialize/clean/interrogate/free each intervention buffer exactly once.
  Framing helpers `number`, `bytes`, `headers`, `hex` are also unchanged.
  No new safety obligations or native lifetime changes. Independent dedicated
  Safety on the final affected paths is requested via Driver; ordinary KATs
  do not establish absence of UB or reuse Safety automatically.

## Integrated acceptance evidence — T-2789

#1329 is integrated through main `bee571d986e1784751c9578ff6589fa0de8c2e88`.
All checks below use integrated tree
`11fe58f213c6b77ecc163e732f71606a6bc922a0`; later documentation-only
commits do not change the measured code. Historical dual-checkout results
above remain historical and do not substitute for these checks.

- Clean locked build: default assigned checkout was overlaid with an exact
  `git archive` of the integrated tree in a `clean=true` container, without
  preheat/shared sccache. Archive SHA-256
  `b3678ff42e79f14326eb7cfbf80a1fb36b4bf9e34720747fb523465460a344d2`.
  `cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution`
  passed with inherited settings. No Cargo dependency/flag changes.
- Adapter/reader: 19 methods passed in that clean container using
  `PYTHONPATH=verification/crs_offline /tmp/T2789-venv/bin/python -m unittest
  discover -s verification/crs-source-reader -p 'test*.py' -v`.
  Pinned wheel was hash-checked and installed offline with `--no-deps
  --require-hashes`; Python 3.13.5, ruamel.yaml 0.18.6.
- Integrated raw ordinary replay: the README CLI with checked-in
  `local-original-host-v1` bindings returned 0; both clients loaded the full
  graph and emitted six phases for each of the two original ordinary requests.
  No official assertion or compatibility conclusion was evaluated.
  Clean build/test logs, exact commands/versions, original/binding bytes,
  mapping including all unexecuted stages, backend frames and raw results:
  artifact `20356060-3652-41a9-86f0-c9c77ddea881`, SHA-256
  `f4600cd2b3e89b54a5bc2c36d7747e07b290c3d9268d4a58aefbb1773bf12ed2`.
- Backend Python controls: `PYTHONPATH=verification/crs_offline
  /opt/venv/bin/python -m unittest discover -s verification/crs_offline
  -p test_explicit_execution.py -v` passed all 9 methods, including actual
  full-graph loading, §2.1 GET/POST/GET isolation, launch/load failures and
  truncated transport. Raw log `70818e54-2094-4f36-9a3a-dfc97e7a3cfd`, SHA-256
  `378559d1c4508fb92a093e143ba2e974fab6e7ac693917eb680bc0a1b9d98574`.
- Existing regressions: `cargo test --workspace --locked` passed (includes §2.1).
  Raw log `0ba62283-001d-4c04-9dcf-3e026adca8c4`, SHA-256
  `d57fed78cc50ff7cf2a5bec1de1fa7ad99737cf7ce5e3da934452b2fd5a40dd7`.
- Format: `cargo +nightly fmt --all -- --check` passed; empty log artifact
  `7ef88159-4db3-4be5-9345-473eda620aaa`.
- Clippy: `cargo clippy --locked -p modsec-unit-replay --all-targets --
  -D warnings` passed. Log `c3213d74-dd67-4ad8-ace6-bbd70dc680bc`, SHA-256
  `581c163c8a074438d21947450713303ea76325933b6336deaad8f5c41ad8ce7d`.
  These three checks ran separately in job `job-0000000000004822`, exit 0.

Integration requirement 1 above is completed. Requirements 2–4 remain OPEN;
GET absent-body *official* semantics are still unresolved despite the declared
local empty-body condition. Direct/indirect §6 inventory above is unchanged.
Independent review and current-head dedicated Safety remain merge conditions;
self-tests neither close this gap nor establish official suite compatibility.

## Main integration refresh — measured 58889c16b08e57c10ababfd1c1c623cc208343fb

Integrated main `f2487b672b79874205ccfd4354fa2d1fdec50e63` without adapter
code changes. Job `job-0000000000004837` ran the following separately on this
integrated revision with inherited Cargo settings; each exited 0:

| Check | Command / scope | Raw artifact |
| --- | --- | --- |
| Provision | Pinned wheel SHA-256 check; offline `pip install --no-index --find-links=/tmp --no-deps --require-hashes -r verification/crs-source-reader/requirements.lock` in fresh venv | `825de938-eaad-45dd-9a8e-dbd4c1a8d8ab` |
| Adapter | `PYTHONPATH=verification/crs_offline /tmp/T2789-venv/bin/python -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v`, 19 methods | `752912f6-01bc-4dc4-b986-7c07800dc533` |
| Backend | Same environment, `-s verification/crs_offline -p test_explicit_execution.py -v`, 9 methods | `dd2281e6-4f25-4d1c-b0d6-35acdda2e526` |
| Regression | `cargo test --workspace --locked`, includes §2.1 | `763b5566-ec63-4efe-ad7c-51e59df1ac28` |
| Format | `cargo +nightly fmt --all -- --check` | `343a6a9a-01b8-488a-b55f-e0b921bd00e6` |
| Clippy | `cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings` | `d424f411-af23-4c02-a5ea-aa4fff1839db` |

Status artifact `708aceb5-b27b-4071-a6a8-ab228135511e`; exact revision artifact
`4debaee3-60d8-46f7-bf4f-2da60d8016cd`. A separate `clean=true` container
(no preheat/shared sccache), whose HEAD was verified as this revision, passed
`cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution`.
Raw clean build log `c781f19d-d869-4d36-b889-8a40f9051178`, SHA-256
`a1598b7ab2143383eafb403030984c3e153642b61000694720be172f560c0f97`.
Earlier retry job 4835 failed provision (ruamel unavailable); 4836 failed artifact
restoration before commands. Neither counts as a test result. Restoring the wheel
to flat `/tmp/ruamel.yaml-0.18.6-py3-none-any.whl` and hash-locked offline
installation resolved the environment failure; no adapter change was needed.
Historical raw ordinary replay above remains historical, not a new official
assertion result. All unexecuted/uncertain scope remains HELD.

### Inventory delta from integrated main

The earlier statement that the indirect inventory was unchanged applies only to
the earlier measured tree. Integrated main now also contains the existing local
MaxMind path: `modsec::geo::GeoDatabase::{open,lookup}`, `Drop::drop`, unsafe
`Send` and `Sync` implementations for `GeoDatabase`, private extern declarations
`modsec_geo_{open,lookup,close}`, their C definitions in `crates/modsec/geo_abi.c`,
and the `lookup` borrowed-field `from_raw_parts` conversion. Native libmaxminddb
open/lookup/close and mapping lifetime are dependency-internal paths; build.rs
compiles the bridge and links maxminddb. These are baseline additions, not new
adapter objects. The declared ordinary profile supplies no Geo database and
makes no Geo execution claim; workspace tests exercise baseline Geo coverage.
Conservatively retain these objects in the indirect review inventory rather than
asserting that every loaded capability was exercised by the two ordinary cases.
The previous detector, regex (also `captures_iter`), and native-runner inventory
still applies. No direct adapter unsafe/FFI object or dependency change.

Existing exact-old-head Safety reports and Merger blockers remain unresolved;
functional tests are not substitutes. Current-head independent review and
itemwise dedicated Safety evidence are still required before merge. No UB,
upstream-default, official-assertion or compatibility pass is inferred here.

## T-2810 — explicitly local ordinary corpus host (gap remains open)

Implementation measured at `494fdec754eb38304321d463cac9e2d61736f398`, based
on merged #1344. No pinned authoritative upstream serialization/default contract
was found in the available source/fixture evidence recorded above. The new
opt-in `verification/crs-source-reader/local_profile.py` therefore declares its
own deterministic local profile, never upstream defaults. Source-present bytes
are validated and copied exactly. A fixed small ordinary vocabulary selects
whole tests independently of expectations/IDs/descriptions/filenames; unsupported
values and controls remain immutable held data. Both clients use the existing
full ordered CRS startup graph and identical explicit inputs. No hooks, network,
input generation, source modifications or instrumentation.

Actual evidence: job `job-0000000000004844`, archive
`b24f8b6e-7b37-4af6-9600-17897fb47b9f` (SHA-256
`0296bed6884da5d973ee9fe23d8fd5da82cf95a439c4e4e8002854e59033cadf`).
It retains commands, programs, configuration, source hashes, environment,
MEX1 bytes, original source bytes/expectations/failures, mapping and raw results.
All 336 files / 5328 tests / 5334 stages remain indexed. 26 ordinary original
stages across 19 files have actual paired six-phase observations, not pass
claims. Immutable stage identity joins execution ordinal to each client's actual
transaction IDs, phase returns/errors/interventions and retained log channels.
Official execution, expectations and compatibility remain HELD, including these
26 stages. Missing native receipts, full audit/error sinks, upstream termination,
response semantics and persistence with omitted tests remain unresolved.

Checks are separate (all passed):

- Build: locked affected backend binary plus C++17 `-Wall -Wextra -Werror`;
  full logs in the archive. Separate `clean=true` container without shared
  sccache/preheat, verified exact SHA above, passed the same locked Rust build;
  artifact `1a3abe2d-3412-4727-80b0-d229e299ef66`.
- Self-tests: 26 reader/adapter methods (7 new normal/boundary/error controls,
  including exact source/absence, whole-test atomicity, expectation independence,
  failed source retention, linkage and failed producers), artifact
  `b081f718-60c1-4810-a04d-76ef6caf4f94`.
- Existing regressions: 9 backend methods including the §2.1 transaction
  isolation control; artifact `2b94cef2-3a0b-4f09-b4ae-c079bb3478dd`.
  No Rust source changed; workspace tests were not duplicated.
- Actual corpus summary: `8c3f0270-87fe-4a29-af6d-28358af4060d`.
- Nightly format: `cargo +nightly fmt --all -- --check`, archive `fmt.log`.
- Affected all-target Clippy: `cargo clippy --locked -p modsec-unit-replay
  --all-targets -- -D warnings`, archive `clippy.log`. Inherited Cargo flags.
- No coverage percentage claimed; no independent verification or safety pass
  inferred from author checks.

§6.2: no added/upgraded direct, transitive, build or development dependency;
Cargo.lock and requirements.lock unchanged. Existing pure Python hash-pinned
ruamel.yaml 0.18.6 (MIT, 2024-02-07) installed offline from the Driver-provided
wheel; SHA-256 `57b53ba33def16c4f3d807c0ccbc00f8a6081827e81ba2491691b76882d0c636`.
Its age exceeds 336 hours. No optional native YAML module, constructors or hooks.
Existing Rust/backend dependencies retain their prior inventory; no advisory
network query and no exhaustive absence-of-vulnerabilities assertion.

§6.4 direct inventory: no new/modified Rust, unsafe function/block/impl, FFI
object or contract. Indirect inventory retains all detector, regex/PCRE2,
MaxMind/Geo and native-client lifecycle objects listed above, including
`Regex::captures_iter`, `cc_capture`, `GeoDatabase::{open,lookup}`, `Drop::drop`,
its `Send`/`Sync` impls, Geo extern declarations and borrowed conversions.
This broadens actual ordinary execution, not those objects' contracts. Native
`explicit_native.cpp::{main,callback,phase}` engine/rules/transaction, callback
borrows and intervention allocations remain indirect review scope. Dedicated
current-head itemwise Safety plus two independent reviews are required before
merge; this inventory is not clearance. Predicate work receives the unchanged
`explicit-execution-v1` boundary and per-source reports in `mapping.json.files`.
No gap self-closure, official assertion pass, §2.2 completion or compatibility
claim is made.
