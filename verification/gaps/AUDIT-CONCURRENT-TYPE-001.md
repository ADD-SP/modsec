# AUDIT-CONCURRENT-TYPE-001: concurrent audit log type rejected

- **Category:** load acceptance / audit configuration behavior.
- **Status:** Open; Rust now accepts both supported routing modes and exposes the selected typed mode to the caller-provided audit sink. Host-owned opt-in storage is now partially implemented (see increments below); native automatic persistence remains unsupported.
- **Found on:** native v3.0.17 comparison at `d44512311803d51171f63cef1c68d325dae4e5e6`; comparison comment #7722035779.
- **Input:** `SecRuleEngine On\nSecAuditLogType Concurrent\n` (with a synthetic local destination only in destination-enabled tests).
- **Native:** public `RulesSet::load` accepts Concurrent; Rust `Engine::load` rejected it as unsupported.
- **Scope:** type acceptance and propagation through existing caller-owned `AuditSink` API only. Real ModSecurity concurrent storage-directory semantics are not implemented; no paths are opened and no records are written except to an in-memory test sink.
- **Regression:** `audit_log_type_configures_caller_owned_dispatch` verifies Serial/Concurrent mode propagation and dispatch; invalid type rejection and absent/default destination behavior are covered. `repeated_audit_log_type_directives_use_last_value_in_both_orders` checks the Rust public loader's effective mode for both repeated-directive orders. This repeated-directive behavior has not been independently compared with native v3.0.17; the native comparison recorded above covers acceptance of a single Concurrent directive only.
- **Follow-up:** full Concurrent directory hierarchy, file format, index/locking and storage lifecycle require a separately scoped implementation; do not treat typed mode propagation as complete storage compatibility.

## T-2671 partial storage delivery (author evidence; independent confirmation pending)

- **Status remains Open / partially implemented.** This extends the earlier routing
  scope; it does not supersede the historical acceptance comparison.
- **Reconfirmed baseline:** `dd33f44312c7eb75878142b81898e922a3695c55` accepts typed
  Concurrent routing but contains no concrete file/index storage adapter. The
  root cause is missing host storage lifecycle, not enum acceptance.
- **Implementation:** `modsec::concurrent_audit::ConcurrentAuditStore` explicitly
  creates a fresh host-owned private root, binds a destination token, and supplies
  per-transaction AuditSink adapters. Independent ordinary IDs receive exclusive
  files in date/minute/second-ID hierarchy and associated TSV path/length/MD5 rows.
  Existing sinks and engine filesystem-free behavior are preserved.
- **Evidence:** `verification/concurrent-audit-storage/REPORT.md`, source programs,
  pristine Appendix A provenance, raw native/Rust outputs and comparison checker.
  Fresh ordinary apple/pear cases confirm distinct A/Z records, equivalent selected
  content after documented timestamp/boundary normalization, hierarchy and index
  associations. Eight-thread public-API regression preserves independent bytes/IDs.
- **Errors/lifecycle:** explicit host opt-in; no writes before finalization or when
  auditing is off; no overwrite on duplicate ID/time; typed underlying I/O errors;
  index failure retains record and disables later writes; drop retains host-owned
  files. Private scratch cleanup is exercised after all users finish.
- **Remaining scope:** native full HTTP index schema, duplicate-ID append semantics,
  directive-configured storage root/permissions, secondary indexes, reopen/restart,
  cross-process coordination and durability are not implemented. Timestamp labels
  are host-supplied structurally checked strings. See bilingual user documentation.
- **Permanent coverage:** `audit_harness::concurrent`,
  `concurrent_audit::tests::index_failure_retains_record_and_stops_later_writes`,
  and `examples/concurrent_audit_garden.rs`. Independent closure is not asserted.


## T-2701 residual investigation

T-2691 independent integration at c55a45ed62fbd589c927dbda9f6dbe2d0707fcea
confirmed 27 bounded adapted controls while retaining two residuals. Ordinary
SecAuditLogStorageDir load admission/validation and retained metadata are now
implemented, without granting rule-controlled filesystem access. Runtime ownership
remains open as AUDIT-STORAGE-DIRECTIVE-001. Native HTTP index metadata remains
open as AUDIT-HTTP-INDEX-001, with exact missing fields, interface blocker and
focused implementation/verification scope. See
verification/audit-storage-residuals/REPORT.md for source, receipts and shared
evidence IDs. Do not close the parent gap on this partial delivery.
