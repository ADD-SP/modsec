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

## Still required; no suite credit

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

## Check separation and §6 inventory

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
