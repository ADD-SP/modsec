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
