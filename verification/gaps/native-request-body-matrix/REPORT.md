# Native v3.0.17 ordinary request-body staging observations

Date: 2026-12-15 UTC. Assignment: T-873 / PR #491, supplemental native-only evidence for author agent-2060.
This is not a Rust comparison, PR review, security evaluation, or compatibility proof.

## Execution and scope

A real local C++17 executable, compiled with g++ and pkg-config modsecurity, invoked only public APIs of the existing /usr/local library.
Runtime: ModSecurity v3.0.17 (Linux); pkg-config: 3.0.17.
No external transactions/traffic, source instrumentation, attack examples, product changes, Git changes, or GitHub edits.
The processConnection addresses and URI are synthetic transaction fields; no sockets are opened.
One immutable compiled ruleset per configuration is reused across eleven fresh transactions, ending with another banana control.
Both configurations load 3 rules with no parser errors.

Content-Type text/plain; no Content-Length is supplied, so append behavior is not conflated with declared header length.
SecRequestBodyAccess On; engine On; request body limit and no-files limit both 8.
The phase-1 public ctl:forceRequestBodyVariable=On action makes REQUEST_BODY observable for the plain-text fixture.
Phase-1 and phase-2 messages log REQUEST_BODY; a separate @streq banana rule checks the positive fruit control.
Every public call, timing, current public getRequestBodyLength(), and intervention snapshot is retained in raw output.
The empty piece is a valid non-null std::string::data() pointer with length zero; no null-pointer behavior is tested.

## Observed results

All phase1, phase2, logging returns were 1. Connection/URI/header-add calls also returned 1.
Phase1 logs an empty body in every case.
No append generated rule log callbacks: phase1 has one callback, and callback count remains one through all appends.
The banana rule matches only when phase2 runs and only for the complete banana value.

| Fixture / supplied pieces | Reject append returns | Reject lengths after appends | Reject phase2 readback | ProcessPartial append returns | Partial phase2 readback |
|---|---|---|---|---|---|
| whole: banana | 1 | 6 | banana | 1 | banana |
| split: ba / na / na | 1,1,1 | 2,4,6 | banana | 1,1,1 | banana |
| split-empty: ba / empty / nana | 1,1,1 | 2,2,6 | banana | 1,1,1 | banana |
| empty-only: empty | 1 | 0 | empty | 1 | empty |
| absent: no append | none | none | empty | none | empty |
| boundary-whole: bananaaa | 1 | 8 | bananaaa | 1 | bananaaa |
| boundary-split: bana / naaa | 1,1 | 4,8 | bananaaa | 1,1 | bananaaa |
| beyond-whole: bananaaaa | 1 | 0 | empty | 0 | bananaaa |
| beyond-split: bana / naaaa | 1,1 | 4,4 | bana | 1,0 | bananaaa |
| beyond-after-boundary: bananaaa / a | 1,1 | 8,8 | bananaaa | 1,0 | bananaaa |
| fresh-whole: banana | 1 | 6 | banana | 1 | banana |

For Reject, each over-limit append returns 1 yet immediately exposes disruptive intervention status 403, with log "Request body limit is marked to reject the request".
That crossing piece is not added; prior pieces remain.
Thus whole/split equivalence holds for the tested accepted bodies, NOT for retained body after a Reject limit crossing.
Do not interpret append return 1 as absence of intervention.
For ProcessPartial, the crossing append returns 0, retains the first 8 bytes, and exposes no intervention (status field 200).
For both configurations all three beyond cases log INBOUND_DATA_ERROR=1 at phase2; other cases log 0.
REQBODY_ERROR=0 everywhere. Both empty-only and absent have empty readback and no fruit-control match under these observations.
No other fixture or stage exposes an intervention. Ordinary nonintervention snapshots have status=200, pause=0, disruptive=0, no URL/log.
Fresh-whole has the same banana behavior after the preceding over-limit transaction; no observed leakage.

## Important observation semantics and limits

The executable intentionally queries intervention after EVERY step. Transaction::intervention() consumes/resets the pending disruptive intervention.
After observing and freeing the append-time 403, the harness continues to phase2 only to obtain logged retained-body values.
The later phase2 nonintervention snapshot does NOT mean the earlier rejection was rescinded, nor predict a connector that leaves it unconsumed.
A real connector would normally honor the earlier intervention rather than continue; this evidence reports the exact measurement call sequence.
No HTTP response is emitted. The reported status is the public intervention status, not a network response code.

Timing: each CALL includes steady_clock elapsed_ns measured around the API call itself. Synchronous rule-log callback formatting/output is included in timed phase calls; the subsequent intervention/length snapshot is excluded.
These are single measurements plus one repeat, not a throughput/latency benchmark. First-call cold overhead and host scheduling are uncontrolled.
timings.tsv contains every measured call from the first two configuration runs.
Rule callback stage tags establish phase1 vs append vs phase2 event timing without internal instrumentation.
No claims about internal execution order, allocations, borrowing, Send, multipart/JSON/XML, response staging, content-length validation, binary values, threading, further calls after a rejected append, disabled engine/body-access, or other limits.
No Rust build or tests ran; no judgment on PR #491 implementation parity.

## Reproduction and integrity

Run ./run.sh in this extracted directory in the prescribed reference image. This rebuilds via pkg-config and executes each configuration twice.
check.py asserts observed fixture results and compares repeated transcripts after removing elapsed_ns and mapping generated unique_id fields to TX.
This normalization only compares the same ordered fresh-transaction sequence; raw outputs retain every original transaction ID and all timing values.
check-results.txt: PASS: 22 fixture/config executions checked; 22 repeat executions have identical normalized transcripts.
These 44 runs are repeated deterministic fixtures, not random differential groups.

environment.txt records OS/compiler, pkg-config prefix/flags/version, ldd resolution, library/source/executable hashes, environment and selected native configure output.
native-configure.log retains the complete existing reference configure log and optional-component summary.
The archive hash matches mission Appendix A: f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
source-integrity.txt compares selected native source/header files with this archive. No native sources were changed.
The historical configure banner says v3.0.16-70-g19257539, while archive name/checksum, installed pkg-config, runtime string, and installed shared object identify 3.0.17.
This existing-image build metadata discrepancy is retained, not silently rewritten; no fresh native rebuild was performed.
An initial harness compile used the wrong namespace for TextLogProperty; fixed to modsecurity::TextLogProperty before all successful runs. No library or fixture behavior was changed to make tests pass.

## Published sources, license, advisory check

Native source: prescribed /opt/modsecurity-v3.0.17.tar.gz and /opt/modsecurity-3.0.17; installed /usr/local.
Upstream source URL: https://github.com/owasp-modsecurity/ModSecurity/tree/v3.0.17 .
native-LICENSE.txt is Apache-2.0 from the reference tree; native-SECURITY.md retains upstream policy.
This uses only existing native reference dependencies; introduces no Rust crates, changes no Cargo.lock, and has no Rust dependency-age admission change.
No cargo audit / cargo deny was needed or run.
Public upstream advisory metadata was fetched read-only from https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories?per_page=100 .
65 published records were returned on this date; HTTP receipt headers and stripped metadata (IDs, publication dates, URLs, severity, version ranges, patch versions) are preserved.
Several listed ranges include 3.0.17, including GHSA-chwp-3pfw-qxhq and GHSA-j26w-g42c-6wqm; this is not a vulnerability-free version.
No advisory reproduction or security testing was attempted; full descriptions and reproduction examples are deliberately not included.
This dependency remains a local reference oracle ONLY, never a production dependency. Advisory results do not certify transitive system-library safety or completeness of the upstream advisory database.
