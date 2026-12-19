# AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001: configured audit integration boundaries

- Category: remaining capability / verification scope, split from
  AUDIT-STORAGE-DIRECTIVE-001 by T-2722. Status: Open; held scopes below are not
  passed, independently confirmed or closed.
- Baseline: d2672995639f1db0fa05c2ce44bb4bb8aa9081f6 (post #1308).
- Implemented ordinary scope: explicit host authorization of configured concurrent
  Native paths; automatic selected logging persistence; optional primary/secondary
  HTTP indexes; native secondary preference; append on repeated ID/instant; sequential
  reopen; ordinary creation permissions; creation-time clock and generated identity.
  Author matched evidence: verification/configured-audit/REPORT.md, native-after.txt,
  rust-after.txt, comparison.txt. Original missing automatic writer distinction is
  preserved in baseline receipts; no claim of complete storage parity follows.
- Remaining / held (not executed as native pairs in this task):
  - T-2795 original counterexamples remain preserved in artifacts
    `88ef17fc-1ea9-49b8-991c-aa455e38f5b5` (report) and
    `d4848042-a5e1-46a7-8f5a-70794c9c31e7` (raw inputs/results), on integrated
    discovery SHA `5eac8011e6b3a0ae3a59c93b4ce746bd466910e6`.
    Author fixes are implemented at `d5e7aa57ae1333b832a9447d6cfd554bdabbf1e9`
    (missing primary/secondary index-parent acceptance with typed retained
    diagnostics and disabled writer) and `9c407c8119f4e2cbb9a6f9b878ef0b3677482619`
    (explicit H in Native/text/JSON). Status: implemented, independent
    re-verification pending; **not closed**. Root causes were a serializer part
    admission/renderer gap and promoting native nonfatal writer initialization
    failure into fatal Rust authorization. No fixture-specific detection is used.
    Permanent regressions: audit_harness::section_h::* and concurrent::configured_*.
    Author paired receipts and remaining limits: verification/audit-storage-residuals/T2795.md.
    The explicit host authorization boundary is unchanged; no parse-only I/O.
  - Serial/JSON automatic configured writers and general Native serializer sections
    beyond A/B/C/E/F/H/Z, default selected unsupported sections, intervened/failed
    inspection. Existing serializer exclusions are returned as typed errors rather
    than silently dropping configured output. Existing serialization gaps remain.
  - Independent/multiple-process writers and their shared index/record locking;
    rotation, crash/partial-write recovery, durability/fsync and cross-process reopen.
    Only one exclusively host-owned writer (including its clones) is supported.
  - Native repeated processLogging/replay side effects. Existing Rust default phase
    idempotency remains; automatic writes attempt once. Explicit replay APIs do not
    themselves dispatch additional configured records.
  - Native persistence failure diagnostics/phase returns beyond the missing-index-parent
    exception above, filesystem mutation,
    unusual filenames/IDs, locale/timezone variations, alternate permission lexical
    forms and platform-specific permission behavior. Rust preserves typed failures
    and disables blind retry after an attempted write. No adversarial/security or
    unsafe filesystem experiments were run.
- Intentional integration boundary: rules alone never authorize filesystem writes.
  `RuleSet::with_configured_audit(private_parent)` is required, and rejects path
  escapes or existing symlinks. Relative paths resolve within that authorization.
  No claimed native arbitrary-path or process-CWD authority is granted by rule text.
- Permanent regressions: audit_harness::concurrent::configured_runtime_* and
  concurrent_audit::configured_tests::*; existing host-owned TSV tests are unchanged.
- Closure requires separately scoped implementation and independent native evidence
  for remaining runtime behavior; no unrelated audit gap is closed by T-2722.

## T-2817 selected Native placeholder increment (independent verification pending)

- Baseline be2847dcc4b1294b7461e124f4f28122ef41f6be accepts H already, but
  recommended ABIJDEFHZ serial output fails with UnsupportedSection(D).
- Native public observations and permanent regressions now preserve D/G/I/J/K
  empty framed sections, canonical ordering and the unconditional post-F separator.
  This narrows the earlier general-Native-section limitation; it does not close
  the original H or runtime residual record. Legacy text/JSON limits remain.
- Evidence/commands/raw results: verification/audit-parts/REPORT.md. Fix production
  commit d8f75e702842f2752c02ecbae40b71f834f7c9a9. Status: implemented,
  independent re-verification pending, not closed. No destination setup fix here.

## T-2818: initialization-error generalization (Open; independent recheck pending)

- Discovery baseline: `be2847dcc4b1294b7461e124f4f28122ef41f6be` (#1346).
- Category: semantic difference; same writer-initialization promotion root cause
  as the retained missing-parent observation, but affecting additional errno paths.
- Minimal originals: zero-rule AZ Concurrent config and inert GET /garden in a
  private tree; directory-as-primary/secondary and missing/file-blocked StorageDir
  parent. Native accepts, diagnoses and disables persistence; baseline Rust returns
  fatal authorization Storage errors. Existing missing-index-parent cases remain
  preserved and are rerun as controls.
- Original author raw artifact: `a9f9d6cd-3b8e-44d2-a32a-f59316eebaaa`.
  Fixed-author matrix, complete snapshots/programs/commands/environment and
  limitations: `06a441e8-faa6-4dbd-a3c0-e27192357b58` and
  `verification/audit-index-init/REPORT.md`.
- Fix: `98a5d2cd1`, tested source checkpoint
  `c860c46de440c1434b9224b10af6acac83f7aa8e`; general nonfatal index-open and
  storage-mkdir initialization diagnostics, no installed writer/no silent retry.
  No recursive parent creation or authorization widening beyond the owned tree.
- Permanent regression:
  `audit_harness::concurrent::configured_initialization_failures_are_nonfatal_and_retain_typed_diagnostics`;
  existing missing-parent, explicit retry, outside-root and healthy index regressions
  retained. Runtime typed/sticky failures and other held scopes above remain.
- Status: implemented, author paired seven cases; **not independently confirmed or
  closed**. Original T-2795 evidence and all remaining parent scopes stay Open.

## T-2827: ordinary runtime record-creation failures (Open)

- Discovery baseline: `805fc99e3aa21e535d4261e0041a30a066767040`, fetched main and
  initial branch, containing #1346 and #1362.
- Category: semantic difference. Successful initialization followed by a preexisting
  ordinary-file day/minute component, or directory at an ordinary record filename,
  makes native logging succeed with a level-1 diagnostic; baseline Rust returned a
  fatal `ConfiguredAudit(Storage(Io))` phase error. No writer-live tree mutation,
  permissions tricks, special files or external destinations are needed.
- Minimized originals, commands, programs, raw baseline/fixed receipts and limits:
  `verification/audit-runtime-failure/REPORT.md` and its immutable artifacts.
- Implemented source checkpoint: `2175b6250e8629c5cd027583513af50175bd8555`.
  Record directory/file creation errors now retain a typed transaction-local
  diagnostic and level-1 debug event, without failing logging or disabling the
  shared writer. Repeated calls stay idempotent without implicit retry. Explicit
  host-owned sinks and all authorization remain unchanged.
- Permanent regression:
  `concurrent_audit::configured_tests::configured_runtime_creation_failures_are_nonfatal_and_transaction_local`.
  Existing healthy/selection/authorization/serialization/index-failure regressions
  remain. Author paired four cases; independent integrated recheck still required.
- Not closed. Record/index write failures, partial writes, replay, unusual IDs,
  independent writers, rotation and every other held scope above remain Open.

## T-2846: bounded configured Serial/JSON delivery (Open)

- Fresh baseline: `18cdda9eef2608c349c956f50ba6fffc28e1704b`;
  integrated main `cc97d6ab82c8134017e0fa09f2a665bfe899afbe`.
- Implemented: explicitly authorized Serial Native/JSON append and Concurrent JSON
  delivery, ordinary complete transactions using existing serializer sections.
  Typed serialization/runtime errors, idempotency and shared-clone complete writes
  are preserved. Serial initialization uses retained nonfatal typed diagnostics;
  T-2817 placeholder and T-2818 Concurrent initialization work are reused unchanged.
- Author source/evidence, finite paired matrix, normalization, reproduction and
  limitations: `verification/audit-configured-writers/REPORT.md`.
  Permanent regressions: `concurrent_audit::configured_tests::configured_serial_*`.
- JSON unsupported sections (including defaults), interrupted/failed inspection,
  machine server identity persistence and default-hostname projection remain held.
  All unrelated runtime/independent-process/recovery/replay scopes above remain Open.
- Status: implemented in bounded scope; independent review and native recheck
  pending, **not closed**. No prior evidence is replaced or promoted to closure.

## T-3372: configured Serial file lifecycle and record association

- Evidence used: Probe 1 summary artifact `451864f0-5a47-4407-b180-4c9693abbe23`
  and Probe 3 report/artifact `f12d21c2-96af-476e-ac39-fba818bc3f6e`, raw bundle
  `7c6274d3-0478-40bc-9f8d-78692fcfb587`. The captures exercise explicitly
  configured `SecAuditLog` Serial output with ABHZ, two transactions, and
  request/response facts. Probe 3 shows two successive complete records and
  that each generated boundary encloses its own transaction sections. Its
  configured Rust path used `with_configured_audit`; the native and Rust bytes
  differ substantially (transaction IDs, request line and empty-section
  rendering among them), so the capture is not evidence of complete parity.
- Existing implementation uses one append-opened serial file per authorized
  ruleset writer, synchronizes complete record writes through shared writer
  state, flushes each record, and closes by normal file ownership/drop. It
  accepts ordinary initialization failure with a typed diagnostic and disables
  the writer, consistent with the configured-writer contract. New public-API
  regression exercises two records across ruleset drop/re-authorization and
  asserts both transaction IDs and two terminal Z sections survive append.
  Existing `configured_serial_*` regressions cover ABHZ/JSON selection,
  append/idempotency and typed initialization/write failures; `serial_file::*`
  covers per-record request/rule association via the host-owned sink.
- This is finite author regression evidence, not an independent native
  confirmation or gap closure. Probe 3 has no SecRule and does not establish
  rule-message association. Native append/reopen/close edge cases, write
  failures, interrupted logging, concurrent processes, rotation and crash
  recovery remain open as already scoped above. No phase-call or Observer
  stream behavior changed.

## T-2845: corrected secondary-directory evidence and storage EEXIST (Open)

- T-2833's secondary-directory finding on
  `e0035e6de513a1bda8e0ce8feb2b445b5e95dea2` used a relative secondary
  path against a different native CWD. It does **not** establish a writer fallback.
  Preserved originals, corrected expected/actual and replay evidence:
  `VERIF-AUDIT-INIT-CWD-001.json`. Identical absolute-path directory-secondary
  configuration writes no records on either engine. The T-2818 absolute-path
  regression contract is retained, not inverted based on that faulty receipt.
- New related actual difference: native accepts EEXIST for an ordinary file at
  StorageDir itself; failure then belongs to each transaction, not initialization.
  General fix and typed regression: `AUDIT-STORAGE-EEXIST-001.json`.
- Author 16-variant paired matrix and archived replay:
  `verification/audit-index-init-recheck/REPORT.md`, artifact
  `49b583e7-ce68-40dc-be8f-ed18ae913ba4`. Independent recheck pending.
  No parent Gap or existing exclusion is closed or claimed passed by this change.

## T-2883: ordinary default/recommended JSON sections (Open)

- Discovery baseline 960803a7f41c46230d80b8ed88a07e58c821bc21 includes #1377/#1387.
- Implemented B/F JSON headers with duplicate/order/case retention and correct
  request printable-octet projection; D/G/I/J/K select no native JSON fields.
  Existing E body now precedes response http_code, matching observed native order.
- The paired configured-default run also exposed a distinct default-selection
  error: native omitted parts are ABCFHZ, not Rust's former ABFHZ. Shared selection
  now includes C; explicit recommended parts are unchanged.
- Stable children AUDIT-JSON-ORDINARY-SECTIONS-001 and AUDIT-IMPLICIT-PARTS-C-001
  preserve roots, evidence and regression references. Source implementation
  4ad5cafaf16aac581306e1db61a98595cd4b0e76; actual paired evidence and commands:
  verification/audit-json-sections/REPORT.md.
- Historical unsupported-default JSON exclusions above are narrowed only for the
  ordinary complete, explicitly supplied-facts scope. Interrupted/failed inspection,
  absent F facts, machine identity, default hostname and unrelated writer/recovery
  limitations remain. Author verified; independent confirmation pending, not closed.
