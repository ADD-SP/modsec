# T-1621: keyed exclusion re-selection / 按键排除后重新选择

## Behavior / 行为

An exclusion target for a registered custom collection is metadata, not another positive selector. Given `ORCHARD|!ORCHARD:apricot|!ORCHARD:guava`, neither keyed excluded member may be reintroduced by resolving its selector independently. / 已注册自定义集合的排除目标是元数据，不是另一项正向选择。对上述目标列表，两个被排除成员均不得因独立解析其选择器而重新加入。

## Permanent regression / 永久回归

`crates/modsec/tests/extension_composition.rs::custom_exclusion_does_not_reselect_excluded_member_as_positive` uses a provider that returns the apricot value both from the broad collection and from an independently selected `ORCHARD:apricot`; a distinguishing capture operator asserts no excluded values reach evaluation. / 回归测试使用同时从集合及独立 `ORCHARD:apricot` 选择器返回 apricot 的 provider，并通过区分性 capture operator 确认排除值未进入求值。

## Discovery and outcome / 发现与结果

The compiled selector slots retained custom exclusion targets as evaluable slots. Custom exclusion slots are now empty, while the positive slot retains its aggregated key-exclusion filter. Run `cargo test -p modsec --test extension_composition custom_exclusion_does_not_reselect_excluded_member_as_positive`. / 编译后的选择器槽位此前保留了可求值的自定义排除目标；现在排除槽位为空，正向槽位仍应用聚合的按键排除。

## Scope / 范围

Extension-only behavior, synthetic fruit fixtures; no native counterpart, builtins, unknowns, or mixed-family policy changed. Self-test only; independent verification remains outstanding. / 仅扩展行为及合成水果夹具；未改变 native、内置项、未知项或混合族策略。仅实现者自测，仍需独立验证。
