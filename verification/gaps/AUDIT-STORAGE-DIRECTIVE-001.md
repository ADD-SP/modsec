# AUDIT-STORAGE-DIRECTIVE-001: configured audit storage ownership

- Category: missing runtime persistence capability; partial load fix.
- Status: Open / partially implemented; independent confirmation pending.
- Discovery: T-2691 on c55a45ed62fbd589c927dbda9f6dbe2d0707fcea, PR #1289.
- Input: `SecAuditLogStorageDir garden`.
- Native: successful zero-rule load (0). Rust baseline: rejected at line 1.
- T-2701: ordinary grammar/validation, case variants and last-value retention
  implemented with public metadata accessor. No filesystem side effects during load.
- Remaining: native writer initialization and automatic rule-configured root,
  permissions, repeated-ID behavior, secondary indexes and reopen semantics.
  Existing host-owned ConcurrentAuditStore is deliberately opt-in, fresh-root and
  exclusive-create; a configured label must not silently authorize filesystem I/O.
- Evidence/reproduction: verification/audit-storage-residuals/REPORT.md,
  load.cc, native-load.txt; original shared report/evidence IDs there.
- Permanent regression: audit_harness::destination::
  storage_directory_native_load_matrix_and_metadata_are_isolated and
  storage_directory_does_not_authorize_or_change_host_dispatch.
- Related: AUDIT-CONCURRENT-TYPE-001, AUDIT-HTTP-INDEX-001.
- Closure requires independent verification and the remaining runtime scope.

## T-2722 configured runtime increment (author evidence; independent review pending)

Post-#1308 baseline d2672995639f1db0fa05c2ce44bb4bb8aa9081f6 was freshly reproduced:
native On/Concurrent/AZ with configured index/storage paths writes both on
processLogging; Rust loads identically but writes neither. Baseline sources are
retained at f9113cf961829095ed007eb6c401c1079d951b6d and raw observations are in
verification/configured-audit/. This is the same missing automatic writer root
cause, not a new gap or a closed load-only issue.

`RuleSet::with_configured_audit` now explicitly authorizes the actual configured
paths beneath a host-owned private parent. Its transactions automatically persist
selected ordinary Native records and native HTTP index metadata at logging, without
caller-created stores, sinks, serializers or dispatch. The safe default TSV adapter
and audit-filesystem-free rule loading remain unchanged. Ordinary permissions,
secondary-only/both-index routing, storage-only output, repeated-ID append and
sequential reopen are implemented. The fresh nine-case author matrix covers 14
stored transactions (12 indexed), including Off/RelevantOnly initialization.

Status remains **Open / partially implemented; independent confirmation pending**.
The earlier remaining-scope bullets are historical and superseded for the tested
ordinary range above. Remaining runtime subscopes are explicitly split into
AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001; no related serializer/HTTP-index gap is closed.
Full commands, raw results, normalization and limitations:
verification/configured-audit/REPORT.md. Permanent regressions:
audit_harness::concurrent::configured_runtime_* and
concurrent_audit::configured_tests::*.
