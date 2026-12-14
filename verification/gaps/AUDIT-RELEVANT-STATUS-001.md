# AUDIT-RELEVANT-STATUS-001: malformed status pattern load acceptance

- **Category:** load acceptance / runtime diagnostic behavior.
- **Status:** Open; Rust accepts the directive at load time and returns a structured transaction error if a response status causes the malformed pattern to be evaluated. No valid match is fabricated.
- **Found on:** PR #185 revision `295fb0bc68639b848eeb5d7e709eb5ac56ae8682`; native observation comment #6339728688.
- **Scope:** `SecAuditLogRelevantStatus "("` only. Native v3.0.17 load-only fixture accepted this directive with an ordinary rule. This does not establish native runtime behavior for malformed patterns.
- **Implementation:** preserve regex compilation failure text in the immutable ruleset; evaluate lazily during RelevantOnly logging and surface `TransactionError::InvalidAuditRelevantStatus`. A missing response status does not attempt evaluation and yields false. Off/On modes do not evaluate the pattern.
- **Limitations:** no malformed-pattern native execution, crash probing, or security investigation was performed. Whether runtime native behavior matches remains unverified. TX selector behavior is separate and tracked in TX-003.
- **Regression:** `relevant_status_selects_response_status_without_changing_retained_messages` asserts valid matching and ordinary nonmatching/missing-status outcomes; malformed directive load acceptance and attempted-use diagnostic are asserted separately in that test.
