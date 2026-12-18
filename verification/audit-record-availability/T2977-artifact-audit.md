# T-2977 artifact audit: selected F and H source metadata

## Scope and provenance

This is an independent inspection of artifact `28d31e17-c95e-4950-ba49-02b23501fafc` (SHA-256 `148e013ad5accaeddb5338fd855546af7fc8bf06cc7715e6971ec15cc7a4c545`), for the report's stated baseline `8dc3adb58cf80f21294495814787e83016c6e4a9`. The artifact was unpacked without modifying its captured files. This is not a new native-engine run and does not close `REG-ACTUAL-AUDIT-RECORD-004`.

## Call/condition audit

The captured Rust client loads `SecAuditEngine On`, `SecAuditLogType Serial`, `SecAuditLogParts ABFHZ`, then runs three isolated GET/PATCH/GET transactions. For each, it calls `process_request_headers`, derives status 200 or the returned denial status, attaches that status and `Content-Length: 0`, calls `process_response_headers`, then `process_logging`. Thus F is selected and response facts are explicitly supplied even after the phase-1 denial; this is not a test with an omitted response.

## Paired observation

Contrary to `REPORT.txt`, `rust-normalized.txt` contains the intervened transaction's F section with `HTTP/1.1 419` and `Content-Length: 0`. The corresponding native normalized record has the same F section and values. Therefore the archived successful capture does **not** substantiate selected-F loss. Its separate H discrepancy is visible: native says `[file "fresh.conf"] [line "6"]`, Rust says `[file ""] [line "0"]`. This is evidence of an H source-location difference in this one capture only; it does not establish why it occurs or its general scope. Transaction ID values also differ and are not evidence about F.

## Controls and local check

The artifact contains GET controls before and after PATCH; the report records status 200 for both and 419 for PATCH, with asserted rule ID 98231. Current assigned checkout already has a focused regression in `crates/modsec/tests/audit_harness/intervened.rs`: with no attached response facts selected F returns typed `MissingSectionFacts(F)`; with host-attached status/headers and response-header phase, F and H serialize; selected AZ works without unselected response facts and separate transactions remain isolated. Command run: `CARGO_NET_OFFLINE=true cargo test -p modsec --test audit_harness intervened --locked`; 2 passed, 0 failed, 86 filtered. This is self-test, not an independent verifier run.

## Conclusion / limits

No production change is justified by this artifact for F: its raw paired capture shows F on both sides. The report's prose and stored normalized output conflict, so preserve both and resolve the discrepancy before treating the prose as a valid counterexample. H source metadata remains a separately scoped observation and `REG-ACTUAL-AUDIT-RECORD-004` remains open. No full audit compatibility or Gap closure is claimed.
