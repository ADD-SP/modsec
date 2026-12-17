# Named query-argument pattern selection

`SecRule ARGS_GET:/pattern/` and `SecRule ARGS_POST:/pattern/` compile a slash-delimited member-name selector through the existing target-list matcher. Pattern-selected candidates retain their ordinary rule, chain, logging, and transaction-action behavior. Exact named selectors are unchanged.

This is a bounded implementation increment. It does not claim full parity for pattern-selected candidate ordering/effects or count-variable patterns; those behaviors remain separate compatibility gaps. See `verification/gaps/ARGS-QUERY-NAME-PATTERN-001.md` for the public counterexample and evidence scope.

The participating Designer's exact-checkpoint source-built paired measurement for this PR head (`5879c2f8ca2e61809d302b0f17fd75a429235ee9`) is retained under `verification/gaps/ARGS-QUERY-NAME-PATTERN-001/evidence/exact-5879c2f8/`. It reports 17/28 to 24/28 ordered projections; the public positive chain and simple-rule effects now agree, while the named residuals remain open. This is author-team evidence, not independent verification.
