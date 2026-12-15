# Transaction-local rule-engine mode

A supported `ctl:ruleEngine` action in `SecRule` or `SecAction` sets the effective mode of the current transaction to `DetectionOnly`. A phase-1 startup action therefore affects later actions in that phase and later phase invocations. It does not mutate the immutable shared `RuleSet`; each new transaction starts from the ruleset's configured mode. This implementation is intentionally scoped to the measured `DetectionOnly` value; other values are load errors.

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,ctl:ruleEngine=DetectionOnly"
```

See the [English measurement and regression record](../verification/gaps/T1077-ctl-rule-engine.md) and [Chinese guide](ctl-rule-engine.zh-CN.md).
