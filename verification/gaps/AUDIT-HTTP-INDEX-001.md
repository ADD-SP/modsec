# AUDIT-HTTP-INDEX-001: concurrent index omits HTTP metadata

- Category: missing output capability / observable schema difference.
- Status: Open; focused follow-up, not implemented by T-2701.
- Found: T-2691 on c55a45ed62fbd589c927dbda9f6dbe2d0707fcea, PR #1289.
- Minimal input: one ordinary Concurrent On transaction with AZ selected.
- Native: HTTP metadata index, absolute record filename, length and MD5.
- Rust: documented ID/relative-path/length/MD5 TSV, no HTTP metadata.
- Evidence: shared report 2fd9b4af-530d-4b3e-917d-d9580d9e42de and archive
  a873c327-deb5-49cc-adb5-7d9f6a7aca84 retain exact inputs and raw On0 rows;
  verification/audit-storage-residuals/REPORT.md inventories each native field
  and public-interface blocker.
- Root cause: existing arbitrary-bytes AuditSink and ID/compact-time sink factory
  do not receive the HTTP fields or UTC offset; AZ bytes cannot reconstruct them.
- Follow-up: add explicit opt-in native-index metadata/formatter and snapshot
  plumbing; preserve current TSV/default behavior and host storage ownership.
  Verify present/absent headers, status/body length, local time, row/file/ID/digest
  association and bounded parallel writes against unmodified native.
- Permanent current-contract coverage: audit_harness::concurrent and the
  concurrent_audit index-failure unit test. This is not native schema coverage;
  future implementation must add selectable same-field schema regressions.
- Related: AUDIT-CONCURRENT-TYPE-001, AUDIT-STORAGE-DIRECTIVE-001.
