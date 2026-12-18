//! Argument and method conversion integration tests.

#[path = "../arguments/args_names_json_probe.rs"]
mod args_names_json_probe;
#[path = "../arguments/args_names_text_macro.rs"]
mod args_names_text_macro;
#[path = "../arguments/json_args_membership.rs"]
mod json_args_membership;
#[path = "../arguments/json_argument_limit.rs"]
mod json_argument_limit;
#[path = "../arguments/keyword_case.rs"]
mod keyword_case;

#[path = "../arguments/method_units.rs"]
mod method_units;

#[path = "../arguments/name_patterns.rs"]
mod name_patterns;

#[path = "../arguments/name_pattern_integration.rs"]
mod name_pattern_integration;

#[path = "../arguments/name_pattern_effects.rs"]
mod name_pattern_effects;

#[path = "../arguments/aggregate_args_retained.rs"]
mod aggregate_args_retained;

#[path = "../arguments/bare_argument_context.rs"]
mod bare_argument_context;

#[path = "../arguments/selected_combined.rs"]
mod selected_combined;

#[path = "../arguments/phase_default_candidates.rs"]
mod phase_default_candidates;
