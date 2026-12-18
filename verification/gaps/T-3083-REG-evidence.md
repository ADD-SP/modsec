# T-3083 official REG paired replay evidence index

**Scope:** REG only, on fixed project SHA `1ba1e3260f0199a04d83e922c5c8452991d1a428`; official ModSecurity v3.0.17 source. This is replay evidence, not a closure claim or a full-compatibility result. Inputs and expectations remain unchanged in the preserved archive.

- Durable raw evidence archive: Swarm artifact `30adf1ec-5f62-407b-98a6-ee28c2a9f0c2`, SHA-256 `049a6ae54114ba15cb25231d41c690b60dafe23cfd587fa3b94c44c17dbf33d7`.
- Machine-readable index: [`T-3083-REG-evidence-index.json`](T-3083-REG-evidence-index.json), SHA-256 `a31a9b27207445aebb04d98c1e68d95cc0fd791c908ac5269bc4f1d83c51e264`. Every record maps original `source#ordinal` to original source SHA, input digest, outcome/assertions, failed check names and digests of paired raw evidence. Raw paired records live in artifact `t3083-full/results.jsonl` in source order; no raw rule/request content is duplicated here.
- Replay command in the manifest: `verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --complete-inventory --rust target/debug/modsec-reference-regression-replay --output /tmp/t3083-full`.

## Reconciliation

198 inventory files, all marked supported, yielded 780 original test records: 776 paired attempts and 4 held for fixture remote-resource dependencies disallowed by offline scope. Native assertions passed in all 776 paired executions. Rust side: 157 passed, 558 failed, 61 held. No process faults were reported. `paired_partial` results are not equivalent to compatibility passes: all 776 paired attempts remain held for incomplete observable coverage. The scored replay exited 1 due to assertion failures. Details and exact raw outputs are in the archive.

## Largest assertion failure groups

- `debug_log` diagnostic-stream predicate absent from public bounded Rust debug: 352 records across 133 source files. This is an observed channel/predicate mismatch, not proof of an adapter bug; its coverage class explicitly disclaims a compatibility claim.
- `parser_error`: 179 failures across 51 files.
- `http_code`: 42 across 15 files.
- `error_log`: 21 across 4 files.
- `audit_log`: 10 across 2 files.

The index provides exact original case IDs, files, and raw-record digests for each failure. Same assertion outcomes do not imply same behavior: consult per-case actual comparison and `side_raw_sha256` in the index/archive. No mapping of resource includes has been inferred or invented.

## Remaining holds / incompleteness

4 remote-resource holds are omitted from paired execution, identified by original case in the index. Every paired execution is held from an overall compatibility conclusion because the comparator had partial observable coverage. The manifest records the specific limits: audit-file comparison lacks semantic normalization against the Rust public serializer; retained metadata/collections lack equivalent projections (including persistent state, capture provenance, expiration); full server/error/debug/audit semantics and other listed host-visible results are not compared. This evidence does not turn engine rejections into adapter faults: the record-level checks, actual load acceptance/errors, and side evidence are retained separately.

## Provenance

Manifest pins source inventory file digests and records binary hashes, dependency lock hash, runtime/version, platform, and build environment. Exact replay provenance and raw outputs are preserved in the artifact; this PR adds only an index, not new engine behavior or new test inputs.
