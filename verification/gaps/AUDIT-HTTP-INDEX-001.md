# AUDIT-HTTP-INDEX-001: concurrent index omits HTTP metadata

- Category: missing output capability / observable schema difference.
- Status: Implemented in T-2710; open pending independent review and re-verification.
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

## T-2710 implementation evidence

- Implementation PR: https://github.com/ADD-SP/modsec/pull/1308.

- Baseline reproduced: `4b2983b6abd299c994b16e61fbe87220d420b42a`;
  ordinary public-API AZ example output is retained in
  `verification/audit-http-index/rust-baseline.txt`; fresh native baseline and
  12 related HTTP/body/auth variants are retained alongside their public-API
  consumers in that directory. See `REPORT.md` for commands and normalization.
- General fix: independent finalized HTTP snapshot plus opt-in native row
  formatter with explicit civil time/offset. The existing TSV contract and
  host-owned storage routing/failure behavior remain unchanged. Production code
  is verified at `45af537fdfdd49a3bdb3f9d19a2a9c707de81c86`.
- Permanent selectable coverage: `audit_harness::concurrent::http_index_*`,
  including genuine AZ bytes/digest, absent/present fields, signed offsets,
  response-stream media/limits/access, Basic auth bytes, validation errors and
  bounded parallel row/file/ID association. Existing TSV controls remain.
- Author checks: 6 focused tests, 58 audit tests, 321 library tests, initial
  GET/POST/GET example, clean locked affected build, nightly fmt and affected
  all-target Clippy pass. Full receipts and unsupported ranges are in REPORT.md.
- Root cause resolved within the declared opt-in ordinary range; automatic
  configured-path persistence and other storage boundaries are separate gaps.
  No independent conclusion or full native-schema default parity is claimed.

- Incremental submission-lifecycle regression: whole-body and coalesced-segment
  public submission without prior attachment, six selection/access/limit modes,
  with distinct host-input/inspection retention assertions and HTTP index rows.
  See REPORT.md incremental review section. These pass without behavior changes;
  submission already updates the transaction request. Gap remains open.
