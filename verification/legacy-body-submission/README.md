# Explicit submission of legacy attached bodies (T-2911)

## Design and user contract

`Transaction::submit_attached_request_body()` applies the same single-chunk
append policy as `submit_request_body`, to bytes already borrowed through
construction, `set_request_body`, `attach_request_body`, or segment completion.
It returns `RequestBodySubmission` before running any processor or phase-two rule.
This fills a missing host operation; it does **not** silently reinterpret a
legacy attachment as submission or change the legacy combined phase outcome.
No streaming is required. Existing `set_request_body` lifecycle restrictions stay.

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\n")?;
let bytes = Vec::from(&b"pear"[..]);
let mut tx = rules.transaction(Request::new("POST").with_request_body(&bytes));
tx.process_request_headers()?;
let submitted = tx.submit_attached_request_body()?;
assert_eq!(submitted.intervention_status, Some(403));
// Normally stop. Only explicit host continuation should call process_request_body.
# Ok::<(), Box<dyn std::error::Error>>(())
```

Reject discards an oversized complete chunk, ProcessPartial borrows its bounded
prefix, and the inbound-data error survives later phase processing independently
of processor errors. No copy is needed. Present empty remains distinct from
absent. Typed errors distinguish absent body, headers not processed, repeated
submission, and late/terminal calls. Errors do not mutate body/policy state.
The append session marks attached results submitted, preventing accidental
resubmission from erasing its earlier overflow history; its retention algorithm
and lifecycle otherwise remain unchanged.

## Evidence and reproduction

Actual initial checkout: `72a6711b58d7353cdafdbf7d7ab3dac61b101c69`.
Refreshed/integrated assignment main: `e004aee19701ef9de863d23c588474fc4e8ffa43`.
Production implementation: `375e458826bdb0751208b243f129b9c6d09d53d5`.
No overlap with #1395 implementation, as checked with its designer; #1395 is
included in the integrated base. Its multi-chunk lane is not duplicated.

* `baseline.rs`, `baseline-72a6711.raw` and its build log are an actual clean,
  locked offline run on initial checkout (not a reconstruction). All three
  attachment origins return `AlreadyPresent` on the existing submission method;
  combined phase processing returns 403 and omits the phase-two TX write.
  `baseline-current.raw` shows that ordinary prior behavior remains intact.
* Matching native sequence: public headers, append, consume intervention, explicit
  phase two, response headers, logging. `results/reject.native.raw`, case
  `beyond-whole`, shows append 403/zero retained bytes, followed by empty-body
  phase-two messages and later TX readback. Body `bananaaaa`, ordinary limit 8.
* `bash verification/legacy-body-submission/run.sh` builds/runs both engines:
  100 actual paired executions (five ordinary empty/small/boundary/over-limit/
  fresh inputs, seven configurations, three attachment origins; strict `set`
  does not support Off and is explicitly not invoked there). All 100 agree on
  the selected observables. Repeated origins/configurations are not claimed as
  unique randomized cases. Raw native output also includes unrelated split cases;
  the comparator explicitly selects only the five named single-chunk inputs.
* `results/` retains exact configs, inputs, raw outputs, comparisons and allowlisted
  versions. Native uses the unchanged earlier `request-reject-phase/native.cpp`
  harness and pristine local v3.0.17, not oracle instrumentation.
* Comparator compares append result, retained length, intervention status, phase
  returns, ordered rule IDs/messages and cumulative message counts. Native deny
  messages are observable through `intervention.log`, unlike pass messages sent
  to the server callback; Rust's `messages()` retains both. Counts normalize this
  channel union, without dropping any rule message. Times/IDs/native prose are
  not compared. Known-answer/fault controls test missing calls, corrupt status,
  missing output, and intervention-message normalization.
* Initial harness compilation failures and initial false mismatch (callback-only
  counting omitted native intervention messages) are retained. Corrected runs
  pass; no engine or upstream expectation was changed to conceal a difference.

Permanent grouped regression:
`CARGO_NET_OFFLINE=true cargo test -p modsec --test request_body_contracts --locked attached_submission`
(three tests, normal/boundary/error, all supported attachment origins, modes,
access, legitimate non-static borrowing, late calls, duplicate submission, native
append coexistence, phase denial 418 distinct from append 403, fresh transaction).
Existing `reject_submission` four tests also passed. Broad regression, clean
build, Clippy, nightly formatting and coverage results are recorded separately
as executed; pending checks are not passes.

## Scope and quality limits

Rapid iteration; §2.2 has not been met. Gap REQUEST-BODY-REJECT-PHASE-001 remains
PARTIAL, not self-closed. Unconsumed-intervention ordering, arbitrary processor
identity, disk/file input and incremental processor parsing remain outside this
repair. Native does not have Rust's attachment API: host staging is not presented
as an equivalent native append; the explicit new submission call is the matching
stage. The legacy combined method intentionally retains its old 403 behavior.
Independent revalidation and Safety are required before merge.

No dependency versions or Cargo.lock changed (§6.2: no new direct/transitive/build/
dev versions to age-check). No unsafe/FFI code or contracts changed. Indirect
§6.4 candidate objects are listed individually in `verification.json`; their
independent results must be tied to the reviewed head. No safety proof claimed.
Coverage thresholds apply at final acceptance; no claim of meeting them here.
