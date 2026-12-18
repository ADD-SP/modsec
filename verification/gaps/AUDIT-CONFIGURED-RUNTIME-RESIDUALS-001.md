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
  - T-2795 preserved two additional public-API observations in shared evidence
    `88ef17fc-1ea9-49b8-991c-aa455e38f5b5` (integrated report) and
    `d4848042-a5e1-46a7-8f5a-70794c9c31e7` (raw archive): Native Concurrent
    AHZ persists while Rust returns `Serialization(UnsupportedSection(H))`;
    with an absent configured index parent native load returns zero with a
    diagnostic and later phases succeed without files, whereas explicit Rust
    authorization returns `Io(NotFound)`. These are preserved observations,
    not reproduced or independently verified on this revision. They remain
    open; neither is evidence to weaken the host authorization boundary.
  - Serial/JSON automatic configured writers and general Native serializer sections
    beyond A/B/C/E/F/Z, default selected unsupported sections, intervened/failed
    inspection. Existing serializer exclusions are returned as typed errors rather
    than silently dropping configured output. Existing serialization gaps remain.
  - Independent/multiple-process writers and their shared index/record locking;
    rotation, crash/partial-write recovery, durability/fsync and cross-process reopen.
    Only one exclusively host-owned writer (including its clones) is supported.
  - Native repeated processLogging/replay side effects. Existing Rust default phase
    idempotency remains; automatic writes attempt once. Explicit replay APIs do not
    themselves dispatch additional configured records.
  - Native persistence failure diagnostics/phase returns, filesystem mutation,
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
