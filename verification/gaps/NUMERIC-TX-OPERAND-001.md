# Numeric request-operator TX operands

- **Category/status:** semantic gap, fixed in the fast-stage Rust engine; v3.0.17 spot-check performed.
- **Scope:** `SecRule` request-variable numeric operators (`@eq`, `@gt`, `@ge`, `@lt`, `@le`) with a TX macro operand. Does not add collection-variable numeric matching or new variable/count syntax.
- **Discovery/fix:** assigned T-180; fixed at `3dc546f375b3cadfcc7827bb11d4cc2b00160a81` by applying the existing safe operator-operand macro expansion at evaluation time and passing its bytes to the existing numeric operator.
- **Evidence:** `cargo test -p modsec --test numeric_dynamic_operands --locked` covers a present operand updated by an earlier SecAction, absent operand behavior, per-transaction isolation, runtime error for unavailable `MATCHED_VAR`, and `t:length` on a benign candidate.
- **Reference spot-check:** local installed libmodsecurity reports version 3.0.17 (`pkg-config --modversion modsecurity`). Synthetic rule set:

  ```apache
  SecRuleEngine On
  SecAction "id:1,phase:1,setvar:TX.threshold=-1,pass,nolog"
  SecRule REQUEST_METHOD "@gt %{TX.threshold}" "id:2,phase:1,deny,status:403"
  ```

  The C API probe compiled against local `pkg-config modsecurity` returned `load=2 error=none` and `headers=1` for a synthetic GET transaction. This is a benign public-API outcome confirming dynamic numeric RHS acceptance and phase-one intervention; it is a single targeted case, not a full outcome matrix.
- **Limits/unverified:** ordinary collection selectors such as `REQUEST_HEADERS:X` remain compile-time rejected with `unsupported operator for collection variable` for numeric operators. The assigned implementation deliberately did not alter that support boundary. CRS 920:807/833/861/886 and full CRS behavior were not executed in this spot-check. Missing TX expands to empty in the existing operator-operand path; existing numeric conversion semantics then apply (including zero fallback). No claim beyond these tests and observations.
