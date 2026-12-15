# Explicit connection-phase processing

A transaction may execute ordinary `SecAction` declarations with `phase:0` by calling `Transaction::process_connection()` before `process_request_headers()`. The connection call is synchronous and optional; existing callers that begin with request headers retain their prior behavior. Rulesets remain immutable and shareable, while each transaction's TX values are isolated.

```rust
use modsec::{Engine, Request};

let rules = Engine.load(
    "SecRuleEngine On\nSecAction \"id:900001,phase:0,pass,log,setvar:TX.fruit=pear\"\nSecRule TX:fruit \"@streq pear\" \"id:900002,phase:1,pass\"\n"
)?;
let mut tx = rules.transaction(Request::new("GET"));
tx.process_connection()?;
assert_eq!(tx.tx_get("fruit")?, Some(&b"pear"[..]));
tx.process_request_headers()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Only numeric `phase:0` on `SecAction` is admitted in this increment. It is not accepted for `SecRule` or `SecDefaultAction`; omitted `SecAction` phase continues to mean phase 1. Call connection processing before request headers: a late call returns the typed `TransactionError::State` error rather than replaying the earlier stage. Repeated connection calls are idempotent and do not repeat actions. Engine mode `Off`, processing errors, and phase observers follow the existing transaction lifecycle conventions.
