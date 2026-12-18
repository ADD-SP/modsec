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
