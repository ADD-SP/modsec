# Current rule member selection

On simple, non-chained rules, the target variables `RULE:severity` and
`RULE:logdata` select only metadata declared on the rule currently being
evaluated. Severity is exposed as its native numeric level (Emergency 0
through Debug 7); a numeric severity remains that number. `RULE:logdata`
returns the configured literal action value. Missing metadata selects no
candidate, whereas an explicitly empty `logdata:''` selects one empty value.
Ordinary `RULE:id` and `RULE:msg` behavior is unchanged. Selection is
call-scoped; adjacent rules and later transactions cannot inherit these
members.

This support does not claim parity for chained-rule ownership, default-action
metadata, alternate spellings/case, or retained-message macro expansion.
Those forms are not broadened by this implementation. In particular this is
not chain lowering or chain metadata propagation.

Reproduce the positive, empty/missing, and adjacent-rule controls with:

```sh
cargo test -p modsec --test rule_messages --locked rule_severity_and_logdata_are_current_rule_members_only
```

The regression uses synthetic fruit labels and transaction-memory state only.
