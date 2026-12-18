#[path = "ordinary_macro_setvars/bare_combined_capture.rs"]
mod bare_combined_capture;
#[path = "ordinary_macro_setvars/bare_query_capture.rs"]
mod bare_query_capture;
#[path = "ordinary_macro_setvars/inbound_data_error_macro.rs"]
mod inbound_data_error_macro;
#[path = "ordinary_macro_setvars/literal_combined_replay.rs"]
mod literal_combined_replay;
#[path = "ordinary_macro_setvars/ordinary_setvar.rs"]
mod ordinary_setvar;
#[path = "ordinary_macro_setvars/pattern_query_context.rs"]
mod pattern_query_context;
#[path = "ordinary_macro_setvars/query_distinct_order.rs"]
mod query_distinct_order;
#[path = "ordinary_macro_setvars/query_singular_name.rs"]
mod query_singular_name;
#[allow(clippy::duplicate_mod)] // Keep the original suite and the T1205 nested registration selectable.
#[path = "ordinary_macro_setvars/repeated_capture_effects.rs"]
mod repeated_capture_effects;
#[path = "ordinary_macro_setvars/repeated_named_query_order.rs"]
mod repeated_named_query_order;
#[path = "ordinary_macro_setvars/setvar_argument_macros.rs"]
mod setvar_argument_macros;
#[path = "ordinary_macro_setvars/setvar_macros.rs"]
mod setvar_macros;
#[path = "ordinary_macro_setvars/setvar_unique_id.rs"]
mod setvar_unique_id;
#[path = "ordinary_macro_setvars/standalone_argument_candidate_setvar.rs"]
mod standalone_argument_candidate_setvar;
#[path = "ordinary_macro_setvars/t1205_keyed_args_get.rs"]
mod t1205_keyed_args_get;

#[path = "ordinary_macro_setvars/query_pattern_grouping.rs"]
mod query_pattern_grouping;

#[path = "ordinary_macro_setvars/query_pattern_source_order.rs"]
mod query_pattern_source_order;

#[path = "ordinary_macro_setvars/name_source_grouping.rs"]
mod name_source_grouping;
#[path = "ordinary_macro_setvars/named_member_projection.rs"]
mod named_member_projection;
#[path = "ordinary_macro_setvars/processor_error_copy.rs"]
mod processor_error_copy;
