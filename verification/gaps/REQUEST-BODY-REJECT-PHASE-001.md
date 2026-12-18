# REQUEST-BODY-REJECT-PHASE-001

- Category: semantic difference; status: PARTIAL / independent revalidation HELD.
- Baseline: `41cff9b5cf085e21558c2c60fd06121aecac5431`; task T2779, linked T2772.
- Counterexample: ordinary text/plain `bananaaaa`, limit 8, Access On, Engine On,
  Reject; native append returns 1, retains zero bytes, requests 403. After the
  host consumes the intervention and explicitly invokes body processing, native
  phase 2 runs, matches an empty scalar predicate and writes TX visible at later
  phases. Rust legacy attachment+processing returns RequestBodyRejected before
  phase-2 evaluation. These are different host sequences, not evidence that all
  rejection paths must continue.
- Root cause: append retention/intervention and phase processing were conflated
  by the complete attachment path. Additive submit_request_body separates these
  operations while preserving the existing attachment error/rejection contracts.
  Additional confirmed root cause: INBOUND_DATA_ERROR had macro state but no
  direct variable resolver; phase-2 @eq1 denial did not execute. Resolver now
  shares transaction state independently of REQBODY_ERROR.
- Fix candidate: `f12d79d217185ead7ab10242f5bb5e5fc92f596b`, production commits
  a7d14ddf and 1635b97a; evidence and raw inputs/results in
  `verification/request-reject-phase/`, including original failed regression.
- Permanent regression: request_body_contracts::reject_submission (3 tests),
  On/DetectionOnly/Off, Access Off, at/over limit, ProcessPartial, empty body,
  direct-rule denial, TX/message/phase linkage, errors and fresh transaction.
- Scope still HELD: native multi-chunk Rust equivalence; unconsumed intervention
  ordering; other processors; legacy attachment equivalence. Do not close before
  independent revalidation or treat selector projection as the producer fix.
- Integration follow-up: merged current main 3fc87795 in
  `4ccc806491e551a7b5ec453bc2737b9e6563c177`, preserving main form-error
  scalar initialization and explicit submission state. Actual three-way conflicts,
  resolution, 58 request-body tests, clean locked build, workspace tests, §2.1,
  Clippy and corrected fmt results are recorded in the bilingual evidence README
  and `checks/integration/`. Status remains PARTIAL; independent new-head
  revalidation/Safety and all excluded scopes remain HELD.

- Native composition follow-up: permanent request_body_contracts::native_composition
  covers explicit Reject/Partial/boundary continuation through Geo and detector
  paths, shared database/transaction threads, owner lifecycle and ordinary errors.
  At 277c83d5adba1225700a188f58b7f217524dafd3: 61 body contracts,
  329 library tests, example, fmt, Clippy and three ASan+UBSan native-composition
  cases passed (job-0000000000004885; archive 4789de4b-fd11-40b9-b28d-f975ae4bf22c).
  Current-main merge 15aeb6d0db5e44d40f8d931bee84bfcab9d9eb8d includes
  078f0ec1494956c34b8e8c3a90bbc59bb585ef80 without conflict; clean locked
  build passed. Complete corrected indirect Geo/Send/Sync and detector inventory,
  exact commands and diagnostic limits are in the bilingual evidence README.
  Current-head tests/reviews/Safety remain HELD until measured; status PARTIAL.

### 2026-12-18 actual-main reconciliation
Main 7c9afeb7a35839980eb7bf6f834360c0078a5de4 integrated in d1e509940c493fa7c5785a8cee53634b7de4def8.
Only textual conflict: grouped request_body_contracts module declarations; retained
both sides. Main compile/evaluate changes preserved. Integration regression found
submit_request_body accepted an Off transaction after evaluate_logging; invocation
counter guards now preserve documented TooLate semantics, with no mutation.
Permanent regression: reject_submission::submission_rejects_late_inactive_phase_calls_without_mutation.
Commands and raw failing/passing logs: verification/request-reject-phase/checks/main-reconciliation/.
No new reference compatibility claim. Overall PARTIAL; fresh checks, independent
review/Safety and all previously excluded scope HELD until separately reported.

### 2026-12-18 scalar/main integration follow-up
Main f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284 integrated as
029c3611e4a1d9a39caa06d34996facbaf6ef8b6, preserving independent
INBOUND_DATA_ERROR and URLENCODED_ERROR state methods and selector arms.
Main 18cdda9eef2608c349c956f50ba6fffc28e1704b integrated without conflict as
da68e799e359c2d2bd22767735952fa73283be0d. Exact commands, clean locked build,
body70/messages295/audit78/lib331/ctl6, §2.1, Clippy/fmt and raw reference reruns
are recorded in bilingual request-reject-phase README and checks/current-main/.
Removed test-target invocation failure is retained and corrected using the grouped
message_logging module selector; no dropped assertions or producer-specific bypass.
No dependency/lock or unsafe contract changes. Dedicated latest Safety report
6406522183 still has insufficient Geo evidence; current-head reviews/Safety/merge
HELD. Status remains PARTIAL; excluded and unexecuted scope remains HELD.

### Original T2772 scalar-only observation (historical, retained)

- Category/status: semantic difference; open, producer scope held outside T-2772.
- Found on: `379b3ee767946ed2289452350cab37f154405961`; retained on `e56e5d7eefebe74884a8fb70e0e43fbd7370b61e`.
- Input: body `apple`, request-body limit 3, Reject, engine On, access On. `verification/body-projection/reject.conf` and `reject-enabled.conf` include P2 empty-scalar predicates, standalone and grouped.
- Native v3.0.17: append reports 403 intervention; explicit subsequent `processRequestBody()` returns 1 and executes empty-body predicates.
- Rust: `process_request_body()` returns `RequestBodyRejected { status: 403 }`, omitting P2 evaluation; cumulative later message lists consequently differ. Request-body scalar readback remains empty; original host bytes remain attached.
- Reproduction/raw evidence: body projection README and artifact `6b76d6a0-597d-4d80-83a1-304ca7dc7adc`; baseline raw transcripts checked in.
- Relationship: not the same root cause as `REQUEST-BODY-ACCESS-LIMIT-001` (which protects rejection even with Access Off). Do not close either based on scalar-only tests. T2766 producer behavior is explicitly not modified by T2772.
- Regression retention: synthetic config and baseline transcripts are permanent; the existing Rust Reject regression continues to assert 403. No passing compatibility assertion is claimed for native's post-Reject P2 evaluation.

Integration does not close the held legacy-attachment discrepancy above.

### T-2911 explicit legacy attachment submission (2026-12-18)

Status remains PARTIAL; independent revalidation pending. Initial actual checkout
72a6711b58d7353cdafdbf7d7ab3dac61b101c69; refreshed base
e004aee19701ef9de863d23c588474fc4e8ffa43 includes #1395. Concrete overlap checked
with its designer: multi-chunk retention/lifecycle is not duplicated.

Missing operation: construction/set/attach already borrows complete bytes, but
submit_request_body rejects AlreadyPresent; the combined phase call returns 403
without phase-two TX effects. New explicit submit_attached_request_body applies
shared single-chunk policy before any phase, returning the typed host decision.
Ordinary legacy combined behavior is intentionally preserved, not silently changed.
Missing/duplicate/late submission errors are typed and nonmutating; native append
results cannot be resubmitted and lose prior overflow history.

Production candidate 375e458826bdb0751208b243f129b9c6d09d53d5. Permanent regression:
request_body_contracts::attached_submission (3 tests). Raw clean old-path run on
initial checkout, current preserved old behavior, small synthetic inputs/configs,
100 actual matching-public-stage paired executions, versions, commands, initial
tool failures and corrected channel normalization are retained under
verification/legacy-body-submission/. See bilingual README and verification.json
for exact boundaries and per-object indirect Safety candidates. No dependency or
unsafe contract changes. No self-closure, independent conclusion or full legacy
lifecycle compatibility claimed.
