# Transaction-local rule engine controls

Ordinary `SecRule` and `SecAction` support `ctl:ruleEngine=On`, `Off`, and
`DetectionOnly` (case-insensitive). Invalid modes are load-time syntax errors.
Controls do not alter the immutable ruleset or other transactions.

Non-disruptive controls run in their listed order, before the rule's disruptive
action, regardless of where `deny` appears in the action text. `DetectionOnly`
continues evaluation without disruption; `On` enables disruption, including on
the controlling rule. `Off` suppresses disruption immediately, but the remaining
rules of the current phase still execute. Subsequent phases do not evaluate
rules, including logging. An initially Off transaction never executes a control
rule and therefore cannot turn itself on.

`Transaction::rule_engine_mode()` reports the current transaction mode;
`rule_engine_mode_setting()` continues to report configuration provenance.
See `verification/gaps/evidence/T2803/REPORT.md` for measured scope and exclusions.

Phase-one controls also select the transaction's effective request-body policy
mode. With an explicit `SecRequestBodyLimitAction Reject`, On may reject an
oversized body while DetectionOnly and Off do not. Omitted limit-action defaults
remain a separately recorded compatibility gap; no defaults are changed here.
