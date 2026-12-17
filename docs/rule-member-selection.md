# Current rule member selection

On simple, non-chained rules, the target variables `RULE:severity` and
`RULE:logdata` select only metadata declared on the rule currently being
evaluated. Severity is exposed as its native numeric level (Emergency 0
through Debug 7); a numeric severity remains that number. `RULE:logdata`
projects its configured value after expanding transaction macros against the live
transaction at evaluation time. A missing TX reference expands to an empty value;
missing metadata selects no candidate. Explicitly empty `logdata:''` remains
rejected at load time.
Ordinary `RULE:id` and `RULE:msg` behavior is unchanged. Selection is
call-scoped; adjacent rules and later transactions cannot inherit these
members.

The selection also works in an ordinary member of a completed chain when the
metadata is inherited from its starter. Explicit continuation metadata continues
to take precedence, and retained messages keep the selected message owner
semantics. This does not broaden default-action metadata or other macro contexts.

Reproduce the positive, empty/missing, and adjacent-rule controls with:

```sh
cargo test -p modsec --test message_logging --locked
cargo test -p modsec --test message_logging --locked rule_messages::rule_severity_and_logdata_are_current_rule_members_only -- --exact
```

The regression uses synthetic fruit labels and transaction-memory state only.
