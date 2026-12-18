# Synchronous request-body chunk staging

This page describes direct staging with `RequestBodyBuffer::append` and `RequestBodySegments`, not transaction-bound append. The same buffer also supplies coalescing storage for [`Transaction::begin_request_body_append`](../request-body-append.md), which applies ordinary body limits per append. Its transaction continues borrowing storage after session finish/drop; do not clear it until all such borrows end.

`RequestBodyBuffer` is caller-owned byte staging for hosts that receive a body in chunks. Append ordinary borrowed byte slices (including empty slices); after successful request-header processing attach `buffer.as_slice()` once with `Transaction::set_request_body`, then call `process_request_body` once. Appending itself does not touch a transaction, apply limits, parse fields, invoke observers, or evaluate rules. Existing request-body policy is applied at the normal body phase to the complete concatenation. The original whole-slice path remains zero-copy; staging necessarily copies each appended chunk once into contiguous caller-owned storage.

Keep the buffer alive and immutable for the transaction/request-body decision lifetime. Clear/reuse it only after all transactions and body-borrowing results have ended. A buffer that remains unattached represents no supplied body; attaching an empty buffer represents a present empty body. Allocation and length overflow are returned by `append` without changing the buffer. Attachment errors retain the established `RequestBodyAttachError` precedence and leave transaction and buffer unchanged. This is not native append-time enforcement, streaming, or bounded-memory intake; policy-limit timing differences remain open.

```rust
use modsec::{Engine, Request, RequestBodyBuffer};
let rules = Engine.load("SecRuleEngine On\n")?;
let mut staged = RequestBodyBuffer::new();
staged.append(b"fruit=pe")?;
staged.append(b"")?;
staged.append(b"ar")?;
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
tx.set_request_body(staged.as_slice())?;
let outcome = tx.process_request_body()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Validation: `cargo test --locked -p modsec --test request_body_contracts`; whole-slice borrowed behavior and lifecycle error matrix remain covered by `deferred_request_body`. Native v3.0.17 comparison status: pending/omitted in this implementation report; no equivalence claim about append-time statuses or readback is made.

For hosts that already own stable fragment storage and want zero copies during receipt, `RequestBodySegments<'a>` retains borrowed slices across append calls. Call `Transaction::set_request_body_segments(&segments, &mut storage)` after headers and before phase two (one coalescing copy). It accepts non-static slices, empty segments and empty logical bodies; attaching remains explicit, preserving absent versus present-empty. Existing attachment ordering/errors and phase behavior apply. The complete logical body reaches normal form parsing, `REQUEST_BODY`, `REQUEST_BODY_LENGTH`, and later rules. Lifecycle errors use `TransactionError::RequestBodyUnavailable`, while storage failures use `TransactionError::RequestBodyBuffer`; failed lifecycle validation leaves storage/body untouched and can be retried when ordering permits. The transaction borrows caller-owned storage for its lifetime, which must remain immutable until drop. Neither this API nor the legacy helper streams parsing or enforces body limits during append; request-aware extensions observe the body only through existing post-attachment phase callbacks/variables.
