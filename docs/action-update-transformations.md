# Rule-ID transformation updates

`SecRuleUpdateActionById` supports `t:` entries as executable transformations in addition to its existing message and severity metadata updates. A registered transformation is resolved when the configuration is loaded; an unknown name rejects the configuration. Updates apply to matching rule IDs in update-directive order, whether the directive precedes or follows its rule. Defaults and original transformations run first; update transformations are appended afterward. `t:none` clears only transformations accumulated in the update directives (including earlier update directives), not defaults or original rule transformations. Ordinary unsupported update actions remain errors.

```apache
SecRule REQUEST_METHOD "@streq APPLE" "id:42320,phase:1,pass,t:lowercase"
SecRuleUpdateActionById 42320 "t:uppercase"
```

This rule tests the operator input after its original lowercase transform and update uppercase transform. Rule IDs not present are no-ops. This is a deliberately bounded supported update slice; other action-update names continue to be rejected rather than silently accepted.

`log` and `nolog` are also accepted as narrow event-retention updates. Explicitly declared logging (`log` or `nolog`) takes precedence; an update can change the default logging setting when the rule has no explicit logging action. This applies to both SecRule and SecAction targets, regardless of whether the update precedes or follows the target declaration. For logdata, an explicitly declared value takes precedence over an update; when absent, an update supplies the event data. `nolog` does not erase message metadata or suppress later independent rules. Retained records are not evidence that a host callback or audit sink received them.
