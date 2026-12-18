# Scoped request-body append

`Transaction::begin_request_body_append(&mut RequestBodyBuffer)` opens a synchronous,
exclusive input session after request headers and before any body or later phase call.
Existing `submit_request_body`, `attach_request_body`, `set_request_body`, and caller-side
`RequestBodySegments` staging keep their existing behavior. The new session is distinct
from staging: **each append applies the ordinary configured body limit immediately**.

```rust
use modsec::{Engine, Request, RequestBodyBuffer};
let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 8\nSecRequestBodyLimitAction Reject\n")?;
let mut storage = RequestBodyBuffer::new(); // must outlive the transaction
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
let mut input = tx.begin_request_body_append(&mut storage)?;
input.append(b"bana")?;
let crossing = input.append(b"naaaa")?;
assert_eq!(crossing.retained_len, 4);
assert_eq!(crossing.intervention_status, Some(403));
input.finish();
// Stop on intervention unless the host deliberately chooses to continue.
assert_eq!(tx.request_body(), Some(b"bana".as_slice()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Ownership and lifecycle

- The first retained nonempty slice remains borrowed. Empty or discarded chunks do
  not force a copy. A second nonempty retained slice coalesces into reusable
  caller-owned storage. Subsequent retained bytes extend that storage fallibly.
- Opening a valid session clears storage; a lifecycle error leaves it unchanged.
  All slices and storage must remain alive and immutable while borrowed by the
  transaction. This deliberately conservative lifetime also covers copied chunks.
- `body()` reads the current retained prefix. The transaction itself is exclusively
  borrowed until `finish()` or normal drop; both attach the same retained bytes
  without allocation or phase execution. Drop is **not** rollback. No append leaves
  the body absent; an empty append creates a present-empty body. A finished present
  body cannot be reopened or replaced. Forgetting a session bypasses finalization;
  it must not be used as cancellation (append flags/notifications already happened).
- Typed attachment errors distinguish missing header processing, already-present
  body and too-late input. A phase-one intervention or any body/later phase call
  closes the window, including inactive calls. Off mode permits append, as the
  single-submission API does. No async runtime, global lock, or unsafe code is added.

## Append versus phase processing

Within the limit, ordinary split and whole input have identical content. Equality
is accepted; zero means unlimited. For limit 8, whole `bananaaaa` under Reject
retains empty, while `bana` then `naaaa` retains `bana`. The crossing chunk is
omitted, not truncated. Reject requests 403 only in Engine On; omitted action
also omits the chunk but requests no intervention. ProcessPartial retains exactly
the remaining prefix and reports `append_succeeded = false` on crossing. Returned
`retained_len` is cumulative. An empty append succeeds even when exactly at limit.
A later fitting chunk after Reject may still be retained; INBOUND_DATA_ERROR stays
latched for subsequent phases. Off/DetectionOnly suppress append intervention,
not retention policy. The host must inspect every append result.

No append runs rules, parses a processor, or synthesizes a phase-two outcome.
After the session, the host can deliberately continue with `process_request_body`
to inspect retained data. Append overflow remains independent of processor errors;
ordinary append overflow alone does not set REQBODY_ERROR. Existing no-files limits,
processor selection, parsing, phase rules and their interventions still apply at
phase processing. The accessor continues to expose retained bytes in later phases.

## Validation and remaining limits

`verification/gaps/REQUEST-BODY-CHUNK-APPEND-001/t2885/` preserves an actual 22-case
paired run against pristine local v3.0.17 using the unchanged earlier public-API
native harness and configurations. It records append results, retained lengths,
interventions, phase returns, body/error readback and fruit-control matching.
The comparator has known-answer and injected-fault tests. Integrated regressions
cover three actions, boundaries, prior prefixes, subsequent fitting chunks, binary
bytes, empty/absent, lifecycle errors, thread transfer and deferred no-files policy.

This is bounded ordinary-byte append support, **not incremental processor parsing**,
file/disk streaming, response append, or full native lifecycle/API identity. Host
buffering still needs memory proportional to retained bytes, and limit zero is
unbounded. Multiple nonempty chunks require copying to provide the existing
contiguous borrowed phase API; scatter/gather rule evaluation is not implemented.
Allocator exhaustion/usize-overflow branches are checked but not fault-injected in
the engine tests. No general processor/limit compatibility or Gap closure is claimed;
independent review and reproduction remain required.

Review follow-up: `request_body_contracts::append_lifecycle::benign_append_native_paths_across_scoped_threads`
exercises append-fed `@detectSQLi`, `@detectXSS` and `@geoLookup` using only empty,
binary, ordinary fruit text and the local Geo fixture IP. Borrowed and coalesced
input, exact/crossing limits, shared rulesets, scoped session/transaction movement,
later-phase readback and storage reuse are asserted. These ordinary negative detector
controls are not attack-detection accuracy tests or independent Safety evidence.
