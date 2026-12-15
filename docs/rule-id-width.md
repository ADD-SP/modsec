# Rule identifier width

Compiled rule identifiers use the public `modsec::RuleId` alias (`u64`). The
intentional public API migration widens `Outcome::Deny::rule_id`, retained
`RuleMessage::rule_id`, rule and TX observations, extension context accessors,
and `RuleSet::rule_origin` arguments from `u32` to `u64`. Downstream code with
explicit `u32` fields or bindings must convert or adopt `RuleId`; there is no
implicit truncating conversion. Rule/action loading, duplicate detection,
metadata updates and execution compare the complete value.

This is not a claim that every native selector accepts the full identity
domain. Static `SecRuleRemoveById` and runtime `ctl:ruleRemoveById` use a
separate, narrower selector projection: non-negative signed 32-bit decimal
operands. They must not be implemented by truncating a rule's identity. Other
selectors, including `SecRuleUpdateActionById` and
`SecRuleUpdateTargetById`, operate on full rule IDs in the supported paths.
Native observations and their limits are preserved under
`verification/gaps/T860-native-evidence/`; run the Rust reproductions with
`cargo test -p modsec --test phase1 rule_id --locked`.

## Measured boundary and remaining scope

The native v3.0.17 public-API evidence includes 139 synthetic observations,
including ID `7730636769` and ordinary ID `52004`, full retained message IDs,
`RULE:id` readback, duplicate IDs, selector boundary controls, and distinct
static/runtime removal projections. The original large-ID regression is
represented by `rule_ids_above_u32_are_preserved_across_compile_and_observation`.
Native evidence is a participating designer's measurement, not an independent
verification or an exhaustive semantic claim. It also records untested
arbitrary u64 extrema, chains/range selectors and additional interactions;
these remain outside this focused change. The narrower removal selectors are
explicitly not generalized from full rule identity.
