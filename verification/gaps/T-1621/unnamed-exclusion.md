# T-1621: unnamed custom collection exclusion / 未命名自定义集合排除项

## Behavior / 行为

A registered custom collection may have exactly one positive target and any number of named exclusions for that family. Every exclusion must name a member. An unnamed exclusion must fail loading as `LoadErrorKind::Unsupported` regardless of position; it must not be ignored. / 已注册自定义集合可有一个正向目标及任意多个同族具名排除项；每个排除项都必须指定成员。无论位置如何，无名排除项均须以 `LoadErrorKind::Unsupported` 拒绝加载，不得忽略。

## Permanent regression / 永久回归

`crates/modsec/tests/extension_composition.rs::every_custom_exclusion_must_name_a_member_in_any_position` checks original (`FRUIT|!FRUIT:fig|!FRUIT`), reversed, middle, and multiple-key unnamed exclusions, plus repeated named exclusions, reversed named exclusion, and missing named member. All use a registered synthetic fruit provider. / 对应永久回归测试覆盖原始、反向、中间及多键无名排除，以及重复具名、反向具名和不存在的具名成员；均使用已注册的合成水果 provider。

## Discovery and outcome / 发现与结果

Reported against merged #836: validation checked only the first custom exclusion's selector. The fixed admission predicate checks every custom exclusion. Reproduce with `cargo test -p modsec --test extension_composition every_custom_exclusion_must_name_a_member_in_any_position`. / 针对已合并 #836 的报告：加载校验此前只检查首个自定义排除项。本修复校验全部自定义排除项。复现命令如上。

## Scope / 范围

Extension API only; no native comparison or changes to builtins, unknown-variable policy, or mixed-family support. This record documents the regression and implementation self-test, not independent verification. / 仅扩展 API；不涉及 native 对照，也不改变内置变量、未知变量策略或混合族支持。本记录是回归及实现自测证据，不代表独立验证。
