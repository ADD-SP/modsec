# Named query-argument pattern selection

`SecRule ARGS_GET:/pattern/` and `SecRule ARGS_POST:/pattern/` compile a slash-delimited member-name selector through the existing target-list matcher. Pattern-selected candidates retain their ordinary rule, chain, logging, and transaction-action behavior. Exact named selectors are unchanged.

This is a bounded implementation increment. It does not claim full parity for pattern-selected candidate ordering/effects or count-variable patterns; those behaviors remain separate compatibility gaps. See `verification/gaps/ARGS-QUERY-NAME-PATTERN-001.md` for the public counterexample and evidence scope.
