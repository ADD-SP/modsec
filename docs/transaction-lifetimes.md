# Borrowed transaction lifetime integration

`Transaction<'s, 'r>` borrows its immutable `RuleSet` for `'s` and request/response input for `'r`; these are distinct lifetimes. The ruleset owner must outlive the transaction, while each byte slice and each `Header` descriptor must remain valid for `'r`. A header descriptor contains borrowed name/value data, so keeping only its byte buffers alive is insufficient if the descriptor slice expires.

No `'static` bound is required. A transaction can move to a scoped thread, but cannot outlive any borrowed input or its ruleset. The following consumer example demonstrates stage progression and retaining raw request bytes; raw accessors return supplied input, whereas rule visibility follows phase processing and configured engine policy.

This separate runnable example moves a transaction that borrows stack-local request bytes to a scoped worker. The scope guarantees the worker finishes before either the input or ruleset can expire; `Transaction` needs no `'static` bound.

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let body = [0xff, 0x00, b'x'];
let request = Request::new("POST").with_request_body(&body);
let tx = rules.transaction(request);
std::thread::scope(|scope| {
    scope.spawn(move || {
        assert_eq!(tx.request_body(), Some(body.as_slice()));
    }).join().unwrap();
});
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
use modsec::{Engine, Header, Request};
let rules = Engine.load("SecRuleEngine On")?;
let body = [0xff, 0x00, b'x'];
let header_name = b"content-type";
let header_value = b"application/octet-stream";
let request_headers = [Header { name: header_name, value: header_value }];
let request = Request::new("POST").with_request_body(&body).with_headers(&request_headers);
let mut tx = rules.transaction(request);
assert_eq!(tx.request_body(), Some(body.as_slice()));
tx.process_request_headers()?;
tx.process_request_body()?;
assert_eq!(tx.request_body(), Some(body.as_slice()));
tx.process_response_headers()?;
let response = [0xfe, 0x01];
tx.attach_response_body(&response)?;
assert_eq!(tx.response_body(), Some(response.as_slice()));
tx.process_response_body()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Late attachment is only possible before the corresponding response phase. It does not retroactively affect earlier rule evaluation. Raw accessors expose attached bytes independently of rule visibility; for example, the response body accessor can expose newly attached bytes before response-body rules run. `process_response_body` makes those bytes available to that phase, subject to response-body access configuration.

An immutable old ruleset remains owned while its transactions exist; a newly loaded ruleset can serve new transactions independently:

Loading is synchronous and does not replace the old ruleset. A caller may compile a fresh generation on a scoped worker while the old transaction remains live, then join and use the fresh generation for subsequent transactions. Keep both ruleset owners and all borrowed request buffers alive through their respective transactions; no global generation switch or `'static` input is required. The borrowed-lifetime and transaction-correlation API contract cases share the `transaction_api_contracts` integration binary. `cargo test -p modsec --test observer_regressions transaction_api_contracts:: transaction_api_contracts::borrowed_lifecycle_rule_versions::` exercises this pattern with synthetic fruit labels, byte readback, and distinct old/new rule outcomes.

```rust
use modsec::{Engine, Request};
let old = Engine.load("SecRuleEngine On")?;
let mut in_flight = old.transaction(Request::new("GET"));
in_flight.process_request_headers()?;
let new = Engine.load("SecRuleEngine Off")?;
let mut next = new.transaction(Request::new("GET"));
next.process_request_headers()?;
in_flight.process_response_headers()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Dropping a `Copy` array is not a useful lifetime test: use an owned, non-`Copy` buffer and keep it borrowed by the transaction. The matched positive example below proves the same API accepts the borrow while its owner remains alive:

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let body = vec![0_u8, 1];
let tx = rules.transaction(Request::new("POST").with_request_body(&body));
assert_eq!(tx.request_body(), Some(body.as_slice()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Focused compile-fail contracts (each non-`Copy` owner expires while still borrowed):

```compile_fail
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let tx;
{
    let body = vec![0_u8];
    tx = rules.transaction(Request::new("POST").with_request_body(&body));
}
tx.request_body(); // request bytes do not outlive the transaction
# Ok::<(), Box<dyn std::error::Error>>(())
```

```compile_fail
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let mut tx = rules.transaction(Request::new("GET"));
let response = vec![0_u8];
tx.attach_response_body(&response)?;
let tx = tx;
drop(response);
tx.response_body(); // attached non-Copy owner must remain alive
# Ok::<(), Box<dyn std::error::Error>>(())
```

```compile_fail
use modsec::{Engine, Header, Request};
let rules = Engine.load("SecRuleEngine On")?;
let name = b"X-Fruit".to_vec();
let value = b"pear".to_vec();
let mut tx;
{
    let descriptors = vec![Header { name: &name, value: &value }];
    tx = rules.transaction(Request::new("GET").with_headers(&descriptors));
}
tx.process_request_headers(); // header descriptors, not just their byte owners, must outlive the transaction
# Ok::<(), Box<dyn std::error::Error>>(())
```

```compile_fail
use modsec::{Engine, Request};
let tx;
{
    let rules = Engine.load("SecRuleEngine On")?;
    tx = rules.transaction(Request::new("GET"));
}
tx.process_request_headers(); // ruleset owner must outlive its transaction
# Ok::<(), Box<dyn std::error::Error>>(())
```
