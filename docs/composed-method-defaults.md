# Composed method-rule defaults

`Engine::load_method_sources_composed` is an additive immutable compilation route for the bounded ordinary method and named `ARGS_GET` text-rule subset. It accepts at most one supported phase-1 default declaration per `ConfigSource` unit. Each declaration must be `pass,log` with only `t:lowercase` and/or `t:trim`. Vectors concatenate in input-unit order, preserving repeated transforms; rules before and after declarations receive the effective default. Existing `load`, `load_sources`, and `load_method_sources` keep their prior duplicate-declaration behavior. The route does not broaden directive support and rejects invalid units with source-labelled errors.

Explicit rule transformations remain governed by normal rule semantics: `t:none` resets inherited transformations, after which rule-local transformations apply. The composed result retains rule ordering and origins and is an immutable, reusable `RuleSet`.
