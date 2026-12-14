# CTL-RULE-REMOVE-ID-WHITESPACE-001

- Category: semantic difference (load acceptance)
- Status: confirmed; public grammar mismatch, fix required
- Discovered against: `304343b004277afab15e22067e1338b5af7e9824`
- Original report: PR #121 comment `7709380638`
- Scope: local offline syntax-loading checks only; no security rules or live traffic.

## Evidence and reproduction

Native ModSecurity v3.0.17 was loaded via `pkg-config` (reported version `3.0.17`) and the public C++ `modsecurity::RulesSet::load` API. Minimal source template:

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,ctl:ruleRemoveById=VALUE"
```

With `VALUE=8101 8103-8104`, native rejects (`load=-1`, `Expecting an action, got:   8103-8104\"`). Single ID `8101` and range `8103-8104` each load (`load=1`). Invalid text `8101 nope` rejects (`Expecting an action ... nope`). These are parser/tokenization failures: the native action parser treats the second whitespace-separated token as another action, before action lowering/runtime.

The Rust public `Engine.load` regression at `crates/modsec/tests/phase1.rs::secaction_ctl_rule_remove_by_id_runs_at_runtime` accepts the whitespace-separated ID/range source (and the SecRule counterpart at `ctl_rule_remove_by_id_is_ordered_and_transaction_local` does likewise). Rust's action splitting preserves the value for `ctl_remove_ids`, which recognizes whitespace-separated numeric IDs/ranges. Thus the report is a real load-acceptance discrepancy, not runtime action-lowering behavior. Native's accepted single-ID and range controls are confirmed; no runtime comparison for the rejected list form is possible.

Reproduce native observations with the temporary public-API probe used for this investigation (source in the turn's scratch container):

```sh
g++ /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe && /tmp/probe
```

Rust coverage: `cargo test -p modsec --test phase1 ctl_rule_remove_by_id -- --nocapture`.

## Minimal counterexample

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,ctl:ruleRemoveById=8101 8103-8104"
```

Expected compatibility behavior: reject at load, consistent with native tokenization. Existing Rust runtime controls and single-ID/range hit/miss/fresh-transaction cases must remain covered; preserve this case and evidence when correcting its expected load result. Native evidence above is from v3.0.17; no claim is made about broader rule execution.
