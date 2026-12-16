# TX-SELECTED-NEGATED-MATCH-METADATA-001

- Category/status: semantic difference; fixed locally, awaiting independent v3.0.17 confirmation.
- First public evidence: integrated endpoint `c7590d2df0f80f98ca4b104f9f67f3ccbc018d8d`; public PR #981 comment 7782739259 (full reduced fixture and raw ordered observations).
- Scope: pattern-selected TX text comparisons. Public evidence records 50 ordered message/witness records agreeing except five successful negated selected rules whose logdata is `|` in Rust rather than `TX:fruit_rambutan|RAMBUTAN` in v3.0.17. Literal selector controls agree. Rule decisions and subsequent TX witnesses agree.
- Cause: metadata context was only retained for candidates where the underlying (pre-negation) operator matched. A successful negated selection with no such candidate therefore had no matched name/value context.
- Fix: for a successful negated selected TX selector with no positive candidate, retain the final nonmatching selected candidate as its match context. Candidate visitation, aggregate truth, and positive-candidate precedence remain unchanged.
- Permanent regression: `crates/modsec/tests/labels/tx_regex_numeric.rs::negated_regex_selected_tx_retains_the_last_candidate_match_context` covers two selected fruit candidates, metadata, matched-name assignment and a subsequent witness rule.
- Verification boundary: targeted Rust test passes. Independent before/after paired comparison against the installed unmodified v3.0.17 and exact raw artifact capture are still required; this record does not claim cross-implementation verification or closure.
