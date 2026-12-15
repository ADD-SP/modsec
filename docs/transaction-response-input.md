# Late response input for transactions

`Transaction::attach_response_headers`, `attach_response_status`, and `attach_response_protocol` accept host response metadata after the request has been created and before response-header processing. `attach_response_body` may be called independently, any time before response-body processing. This allows the host to feed response headers/status and body as they arrive, while the transaction keeps its original request and TX state.

All input is borrowed; the caller must keep each slice and its header fields alive for the transaction's borrow lifetime. No bytes are copied. `Some(&[])` means a present empty body or header list, distinct from a missing field. Each field can be supplied only once; use the existing `Request::with_response_*` builder methods to supply data at construction. A typed `ResponseAttachmentError` identifies duplicate input or a closed phase. Attachments after their corresponding phase are rejected, rather than changing already-evaluated results. A `Transaction` remains transferable to a scoped thread when its borrowed inputs are valid there.

For piecewise host input, `ResponseBodyBuilder` provides caller-owned byte accumulation. Append pieces (including empty pieces), then attach its slice once before phase 4. This is whole-body accumulation, not incremental rule evaluation or bounded streaming: the complete bytes are retained by the caller and borrowed by the transaction. Configure response-body MIME/access/limit behavior as usual; enforcement occurs when phase 4 runs, after attachment. The existing `attach_response_body` single-entry and phase guards still apply.

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let mut tx = rules.transaction(Request::new("GET"));
tx.process_request_headers()?;
let protocol = b"HTTP/2";
tx.attach_response_protocol(protocol)?;
let body = [0xff, 0x00];
tx.attach_response_body(&body)?;
tx.process_response_body()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```
