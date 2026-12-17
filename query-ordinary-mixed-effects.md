# Ordinary mixed query and method effects

For a non-chain, non-`multiMatch` rule selecting one literal named `ARGS_GET:<name>` together with `REQUEST_METHOD`, successful candidate effects are applied in candidate order. Capture-dependent TX RHS expressions use the successful candidate's capture immediately before expansion. The rule retains one ordinary message; misses do not write TX state. Other selector families, target update semantics, chains and `multiMatch` are unchanged.

See [中文说明](query-ordinary-mixed-effects.zh-CN.md) and gap record [`verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md`](verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md).
