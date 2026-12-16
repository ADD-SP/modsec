# Rule-ID transformation updates

`SecRuleUpdateActionById` supports `t:` entries as executable transformations in addition to its existing message and severity metadata updates. A registered transformation is resolved when the configuration is loaded; an unknown name rejects the configuration. Updates apply to matching rule IDs in update-directive order, whether the directive precedes or follows its rule. Defaults and original transformations run first; update transformations are appended afterward. `t:none` clears only transformations accumulated in the update directives (including earlier update directives), not defaults or original rule transformations. Ordinary unsupported update actions remain errors.

```apache
SecRule REQUEST_METHOD "@streq APPLE" "id:42320,phase:1,pass,t:lowercase"
SecRuleUpdateActionById 42320 "t:uppercase"
```

This rule tests the operator input after its original lowercase transform and update uppercase transform. Rule IDs not present are no-ops. This is a deliberately bounded supported update slice; other action-update names continue to be rejected rather than silently accepted.

`log` and `nolog` are also accepted for ordinary `SecRule` targets as a narrow event-retention update. A single action-update directive can change retention regardless of whether it precedes or follows the rule declaration; if multiple action-update directives target the same ID, v3.0.17 preserves the rule's declared logging setting. For `SecAction`, v3.0.17 accepts these update entries but leaves its declared logging behavior unchanged. Similarly, updated `logdata` does not replace event data declared on a `SecAction`. `nolog` does not erase message metadata or suppress later independent rules. Retained records are not evidence that a host callback or audit sink received them.
