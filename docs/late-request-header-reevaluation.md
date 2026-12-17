# Explicit late request-header re-evaluation

`Transaction::process_request_headers` retains its existing idempotent repeat-call contract. Hosts that intentionally mirror native same-transaction late phase-1 re-entry may call `re_evaluate_request_headers_after_logging` after `process_logging`. This evaluates ordinary phase-1 rules again against the same request and transaction state: actions may update TX variables and matched rules append actual retained message records. It is not a fresh transaction, a logging-sink operation, or an audit-delivery API. Calls before phase 1 or logging return a typed state error. This opt-in does not alter other phase lifecycles.

The regression test `explicit_late_request_header_reentry_reuses_transaction_state` demonstrates a matching synthetic fruit header, changed TX counter, retained message metadata, default idempotence, a fresh transaction and missing-state error. This bounded behavior does not claim complete ModSecurity compatibility.
