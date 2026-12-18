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
