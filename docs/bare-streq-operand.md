# Bare `@streq` operand

The generated SecRule statement grammar accepts the simple form
`SecRule REQUEST_METHOD @streq POST "id:71003,phase:1,pass,log,msg:'fruit label'"`.
The operator name and its one literal operand form a single unquoted field;
quoted operator strings remain unchanged. This is not a general unquoted-operator
fallback. Incomplete operands, extra fields, malformed actions, and unsupported
operators continue to fail validation. The compiled rule follows the same
operator lowering and evaluation path as a quoted `"@streq POST"` rule.
