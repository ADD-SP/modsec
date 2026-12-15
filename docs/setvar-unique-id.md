# Host-supplied UNIQUE_ID in setvar

Ordinary `SecRule` and `SecAction` TX setvar right-hand sides now expand
`%{UNIQUE_ID}` from the request's host-supplied unique ID. Expansion preserves
bytes (including an explicitly supplied empty value); omission remains a
missing-variable error. No synthetic ID is generated, and this public ID is
separate from any internal observer/transaction token. The value is read from
the current request on every action, so reused rules do not retain a prior
transaction's value.

Regression coverage frames the ID with literal text, then checks the assigned
TX value in a subsequent rule, including a preceding TX macro, empty and
omitted inputs, and two sequential transactions sharing one compiled ruleset.
Native v3.0.17 public-API comparison is not recorded for this slice; no claim
of parity for omitted-ID behavior is made.
