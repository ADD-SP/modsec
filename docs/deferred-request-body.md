# Deferred request body

An enabled transaction that completes `process_request_headers()` with `Outcome::Continue` and no body may accept one complete borrowed byte slice through `set_request_body` before `process_request_body`. The slice is not copied and must outlive the transaction. Existing `Request::with_request_body` remains valid; a present empty slice is distinct from absence. The accessor preserves exact bytes (including NUL and non-UTF-8), and attachment does not reset transaction variables or observer identity.

Attachment before header completion, after a phase-one intervention, in disabled mode, after body/later phase processing, or after a terminal processing error returns `TransactionError::RequestBodyUnavailable` and leaves the request unchanged. A body supplied by the `Request` builder, including an empty body, cannot be replaced. The host should stop after an intervention; this API does not provide streaming or chunked input.

```rust
use modsec::{Engine, Outcome, Request};
let rules = Engine.load("SecRuleEngine On\n").unwrap();
let body = b"fruit=pear";
let mut tx = rules.transaction(Request::new("POST"));
assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
assert_eq!(tx.request_body(), None);
tx.set_request_body(body).unwrap();
assert_eq!(tx.request_body(), Some(body.as_slice()));
assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
```

## Continuing host input after intervention

`Transaction::attach_request_body` is the distinct host-attachment API for a host
that continues feeding bytes after header intervention or with `SecRuleEngine Off`.
Call it after request headers and before any request-body or later phase. It
borrows exact bytes without copying, parsing, changing mode or clearing the earlier
intervention. Subsequent phase behavior is unchanged. Failed execution, duplicate
attachment and late attachment remain errors. `set_request_body` and segment
helpers retain their stricter uninterrupted, enabled-transaction contract.
