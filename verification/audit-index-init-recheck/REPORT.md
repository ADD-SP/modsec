# Audit initialization reconciliation (T-2845)

## Finding and correction

Baseline: `18cdda9eef2608c349c956f50ba6fffc28e1704b`.
The archived T-2833 conclusion (`de1cc9e2-067d-4617-9109-b375f7a89b44`),
program (`bdf65eb7-42da-41ba-8e3d-192759611c7d`) and results
(`53790a51-f803-43db-b373-fbd8acc0817e`) are preserved, not silently replaced.
Its secondary-directory counterexample is a **verification fault**, not evidence
for installing a writer after secondary initialization failure:

- The program creates `ROOT/second.log` as a directory but supplies the literal
  relative `SecAuditLog2 second.log`. Native resolves that against process CWD;
  the Rust authorization API intentionally resolves relative paths beneath ROOT.
- Replaying that exact program with a different private CWD reproduces the archived
  two records and empty primary index, **and finds two index rows at CWD/second.log**.
- Replaying with CWD=ROOT produces no records. Supplying identical absolute paths
  to both engines likewise produces no records. Native reports the secondary-open
  failure. No primary fallback is appropriate.
- The archived missing/blocked storage-parent paths were also relative; those
  receipts cannot establish identical fixtures. The absolute matrix rechecks them.

`Parallel::init` opens primary, then secondary, then initializes StorageDir.
`AuditLog::init` does not install its temporary writer on failure. This agrees
with the corrected public observations; no instrumentation was used.

## Genuine related variant and fix

An ordinary existing file **at StorageDir itself** differs from a regular-file
**parent** of StorageDir. Native `utils::createDir` accepts all EEXIST results,
including the former. Baseline Rust additionally required `root.is_dir()`, emitted
an initialization diagnostic and installed no writer. Native accepts initialization,
then each transaction diagnoses ENOTDIR while creating the day directory.
Native existing level-1 debug messages associate that failure with apple and pear;
all logging calls succeed and both indexes remain empty. Baseline and fixed raw
observations are in the artifact below.

Fix source: `a261251f5bc10df8c7fd71165c11c42d501fcb73`.
Rust now accepts AlreadyExists at storage initialization, retaining the writer so
existing typed, transaction-local record-creation error handling applies. It does
not recognize any test identifier. Missing/file-blocked parents still disable
initialization. Primary/secondary-open failures still disable the writer without
fallback, retry, recursive mkdir, or path-authorization changes. All paths are still
validated before any open. Host-owned explicit sinks are unchanged.

## Evidence and coverage

Author evidence: `49b583e7-ce68-40dc-be8f-ed18ae913ba4`
(SHA-256 `0aa6e1e3e6f73e1c761816a545846c957dcc40acbdb7b282543c2e732b522c42`).
Includes original replay with both CWD choices, initial/fixed paired snapshots,
configs, raw public returns/diagnostics, index/record bytes, native debug receipt,
commands/programs and environment. `paired` is baseline; `fixed-paired` is fixed.
Native archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
pkg-config and runtime identify v3.0.17. Rust 1.100.1, nightly rustfmt 1.12.0.
The initial standalone client was built offline and then rechecked locked; required
clean locked library/check commands are provided below.

The finite matrix has 16 configurations, two inert GET /garden transactions each:
primary, both indexes, secondary-only, storage-only; directory primary/secondary;
secondary-directory with existing storage; secondary-only directory/missing parent;
missing primary/secondary; blocked secondary parent; missing/blocked storage parent;
ordinary file at StorageDir; both index directories. `run.py` supplies identical
absolute configuration and recreates the same private root between sides. CWD is
intentionally different from ROOT. Checker preserves IDs and compares eligible AZ
record bytes after only time/boundary normalization; verifies index identities,
lengths and digests; failure trees are byte-identical. Its inherited record checker
includes known-answer and three corruption controls. The file-storage phase
placement has explicit Rust runtime-vs-init assertions and native raw receipts.

Permanent tests:
- `configured_absolute_index_failures_stop_initialization_in_native_order`
- `configured_existing_storage_file_defers_failure_to_each_transaction`
- Existing primary-directory, missing-parent, storage-blocked, retry, selection,
  typed diagnostics, explicit-sink, and authorization tests remain unchanged.

Reproduce all clean affected checks (from checkout root; isolated new target,
shared compiler cache disabled only for this required clean check):

```sh
bash verification/audit-index-init-recheck/check.sh /tmp/t2845-clean > /tmp/t2845-clean.log 2>&1
```

This runs locked offline build, complete modsec library/audit harness/doc tests,
three-transaction example, nightly fmt, all-target Clippy with inherited flags,
paired matrix, and archived CWD replay. No warmed target removal is needed.
Author targeted run before clean job: 21 concurrent tests passed, 59 filtered.
Clean job results will be recorded on the PR, bound to its exact head.

## Safety inventory and limitations

Production change: one AlreadyExists match guard in
`modsec::RuleSet::with_configured_audit`. Its downstream
`ConcurrentAuditStore::persist` / `ConcurrentAuditSink::write_record` and
transaction-local diagnostics are existing safe paths used by healthy writers.
No unsafe fn/block/impl, FFI contract, synchronization, ownership, or authorization
invariant is added or changed; no affected self-written unsafe object identified.
Reviewers should independently confirm this §6.4 inventory.

Author paired evidence is not independent verification or closure. No random or
full official-suite compatibility claim. Native and Rust phase return conventions
are projected semantically, not equated numerically. Detailed error text, timestamps
and generated boundaries need not match. Serial/JSON configured writers, serializer
residuals, repeated native logging side effects, multi-process coordination,
rotation/durability, record/index partial writes, unusual names/IDs, platform and
permission variants remain excluded as recorded in
`AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001`. No instrumentation, network, live-tree
mutation or test-specific production recognition was used.
