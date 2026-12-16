# REQUEST-SCALAR-COUNT-001 — scalar request-variable cardinality

- Category/status: functional capability, implemented; independent reproduction remains required.
- Scope: `&REQUEST_METHOD`, `&REQUEST_URI`, `&REQUEST_URI_RAW`, `&QUERY_STRING` in ordinary `SecRule` count conditions. `REQUEST_PROTOCOL` is intentionally not included: public evidence does not establish parity when protocol is absent.
- Discovery: integrated SHA `8a52286a91724f75b64ea746d30326e037816ac4`, public PR #980 comment 7783135910.
- Original input: `SecRuleEngine On\nSecRule &REQUEST_METHOD "@eq 1" "id:200199,phase:1,pass,log,t:none,msg:'method-count-one'"`; request `HEAD /library?edition=4`, version 1.1.
- Baseline observation: Rust rejected the rule as Unsupported (“unsupported count target”); source-built native v3.0.17 accepted it and emitted rule ID 200199 / `method-count-one`. These observations are transcribed from public comment 7783135910; its reproducible artifact is `41050b4d-f474-4ea1-af25-95a0fb609ad8`.
- Root cause: compiler admitted collection count selectors but not scalar request-variable families. Existing runtime resolver already models scalar values as a single-value result.
- Fix: admit the four measured scalar families through existing count compilation/resolution; reject keyed forms. No unrelated selector or collection behavior changed.
- Regression: `crates/modsec/tests/request_count.rs::scalar_request_counts_are_single_values_across_phases_and_transactions` checks equal/wrong counts, phase 1 and 2, varied methods, absent and empty query strings, messages/logdata, fresh repeated transactions, and malformed keyed selectors.
- Current verification: targeted test executed successfully on implementation revision (pre-checkpoint working tree). Full source-built before/after paired native evidence for this count feature has not yet been produced in this task; no broad compatibility conclusion is claimed.
