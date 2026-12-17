# Composed source defaults

`Engine::load_sources_composed` composes the supported `SecDefaultAction` transformations by phase. Within one source unit, one default for each phase is permitted; a second default for the same phase remains an error associated with that source and line. Distinct-phase declarations may appear in either order. Defaults from separate units are merged in unit/declaration order within their phase. Ordinary `load_sources` semantics are unchanged.

Composition remains deliberately limited to `phase:1..=5,pass,log` and `t:lowercase`, `t:uppercase`, `t:trim`, or `t:hexEncode`; unsupported directives/options remain errors. Rules retain their own transformations and `t:none` reset behavior.

## Regression and evidence scope

`crates/modsec/tests/composed_sources.rs::one_unit_composes_distinct_phase_defaults_in_either_order_and_isolates_phases` checks phase isolation, both declaration orders, ordered observations, and repeated fresh transactions. The companion duplicate test preserves same-phase rejection. This is a finite synthetic ordinary-rule regression, not a claim of general v3 compatibility. The public v3.0.17 counterexample is a single physical source with phase-2 lowercase and phase-3 uppercase defaults; public paired source-built evidence and bounded observations are recorded in PR #989 comment 7790278362 and its committed evidence record.
