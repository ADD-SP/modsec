# Explicit phase defaults and TX transformations

An explicit phase default transformation is applied to the value evaluated by a matching rule even when the corresponding `SecDefaultAction` appears later in the configuration. For example, a phase-1 rule comparing `TX:fruit` to `apple` with a later phase-1 default `t:lowercase` matches a stored value of `ApPlE`. The transformation affects matching input, not the stored TX value. A rule-local `t:none` resets inherited transformations; appended local transforms retain their normal order.

See [T-1108 compatibility evidence](../verification/gaps/T-1108-phase-default-tx-transform.md) for the v3.0.17 paired measurement, scope, and regression commands. This statement is limited to explicit phases and does not specify implicit phase selection or action execution order.

Default and rule-local transformations compose in declaration order. A rule-local transformation is not duplicated merely because it is also present in `SecDefaultAction`; repeated explicit transformations are not deduplicated. Rule-local `t:none` clears the accumulated sequence at its position. Fruit-label `hexEncode` observations and the implementation scope are recorded in [DEFAULT-TRANSFORM-001](../verification/gaps/DEFAULT-TRANSFORM-001.md).
