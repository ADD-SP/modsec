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
