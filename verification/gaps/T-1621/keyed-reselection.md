# T-1621: keyed exclusion re-selection / 按键排除后重新选择

## Behavior / 行为

An exclusion target for a registered custom collection is metadata, not another positive selector. In particular, `ORCHARD|!ORCHARD:apricot` must not re-add apricot through an independent positive-looking `ORCHARD:apricot` slot. / 已注册自定义集合的排除目标是元数据，不是另一项正向选择。特别是，`ORCHARD|!ORCHARD:apricot` 不得通过独立的正向外观 `ORCHARD:apricot` 槽位重新加入 apricot。

## Permanent regression / 永久回归

`crates/modsec/tests/extension_composition.rs::custom_exclusion_does_not_reselect_excluded_member_as_positive` uses a provider that returns apricot both from the broad collection and independent keyed lookup. Capture observes only the non-excluded broad values, proving apricot cannot reach operator evaluation. / 回归测试使用同时从集合及独立按键查找返回 apricot 的 provider；capture 仅观察到未排除的集合值，证明 apricot 无法进入操作符求值。

## Discovery and outcome / 发现与结果

The compiled selector slots retained custom exclusion targets as evaluable slots; the prior fix emptied those slots but missed an independently keyed positive slot matching an excluded key. The compiler now also suppresses matching keyed positive slots; the broad positive slot retains its aggregate key-exclusion filter. Run `cargo test -p modsec --test extension_composition custom_exclusion_does_not_reselect_excluded_member_as_positive`. / 编译后的选择器槽位此前保留可求值的自定义排除目标；先前修复清空了这些槽位，却遗漏了与排除键相同的独立按键正向槽位。编译器现也抑制匹配排除键的按键正向槽位；集合正向槽位仍应用聚合按键排除。

## Scope / 范围

Extension-only behavior, synthetic fruit fixtures; no native counterpart, builtins, unknowns, or mixed-family policy changed. Self-test only; independent verification remains outstanding. / 仅扩展行为及合成水果夹具；未改变 native、内置项、未知项或混合族策略。仅实现者自测，仍需独立验证。
