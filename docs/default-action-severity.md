# SecDefaultAction severity

`severity:` in a `SecDefaultAction` accepts the eight native names (`EMERGENCY`, `ALERT`, `CRITICAL`, `ERROR`, `WARNING`, `NOTICE`, `INFO`, `DEBUG`, case-insensitively) and signed-parser-compatible nonnegative integer literals. Invalid operands are load errors. The default is phase scoped and can be declared after a rule; a matching message inherits the severity unless that rule supplies its own.

This execution effect is not copied into `RULE:severity`: rule metadata remains absent unless explicitly declared. A matching rule updates transaction `HIGHEST_SEVERITY` with its explicit severity, or the inherited default when no explicit value exists. A fresh transaction starts independently. See the paired §5.5 record `SEVERITY-DEFAULT-001.md` for the measured native v3.0.17 scope and limitations.

`RuleMessage::severity` preserves the existing optional effective action metadata (including an inherited default). `RuleMessage::message_severity()` is the native-compatible message-record projection: it returns that severity when present and numeric zero when absent, matching v3.0.17's retained message severity default without changing `RULE:severity`, `HIGHEST_SEVERITY`, or action execution.
