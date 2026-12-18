//! Shared message projection and logging phase suites.
#[path = "message_logging/current_rule_dynamic_logdata.rs"]
mod current_rule_dynamic_logdata;
#[path = "message_logging/empty_message_behavior.rs"]
mod empty_message_behavior;
#[path = "message_logging/escaped_quote_logdata.rs"]
mod escaped_quote_logdata;
#[path = "message_logging/matched_vars_names_message.rs"]
mod matched_vars_names_message;
#[path = "message_logging/ordinary_log_phase_selection.rs"]
mod ordinary_log_phase_selection;
#[path = "message_logging/repeated_logging.rs"]
mod repeated_logging;
#[path = "message_logging/repeated_logging_evaluation.rs"]
mod repeated_logging_evaluation;
#[path = "message_logging/rule_logdata_colon_copy.rs"]
mod rule_logdata_colon_copy;
#[path = "message_logging/rule_messages.rs"]
mod rule_messages;

#[path = "message_logging/dynamic_message.rs"]
mod dynamic_message;
#[path = "message_logging/log_flag_arguments.rs"]
mod log_flag_arguments;
#[path = "message_logging/log_flag_case.rs"]
mod log_flag_case;
#[path = "message_logging/rule_msg.rs"]
mod rule_msg;

// Phase diagnostics share this behavioral binary while retaining their
// original module paths for individually selectable tests.
#[path = "phase_diagnostics/connection_phase.rs"]
mod connection_phase;
#[path = "phase_diagnostics/ctl_rule_engine.rs"]
mod ctl_rule_engine;
#[path = "phase_diagnostics/debug_log_level.rs"]
mod debug_log_level;
#[path = "phase_diagnostics/debug_log_response_phases.rs"]
mod debug_log_response_phases;
#[path = "phase_diagnostics/duration.rs"]
mod duration;
#[path = "phase_diagnostics/redirect_host_outcome.rs"]
mod redirect_host_outcome;

#[path = "message_logging/argument_substring.rs"]
mod argument_substring;
#[path = "message_logging/plural_selector_identity.rs"]
mod plural_selector_identity;
#[path = "message_logging/quoted_logdata.rs"]
mod quoted_logdata;

#[path = "message_logging/ordinary_host_observation.rs"]
mod ordinary_host_observation;

#[path = "phase_diagnostics/host_debug.rs"]
mod host_debug;

#[path = "message_logging/singular_continuation_identity.rs"]
mod singular_continuation_identity;

#[path = "message_logging/numeric_following_message.rs"]
mod numeric_following_message;

#[path = "message_logging/quoted_labels.rs"]
mod quoted_labels;

#[path = "message_logging/standalone_round_delivery.rs"]
mod standalone_round_delivery;

#[path = "message_logging/diagnostic_chronology.rs"]
mod diagnostic_chronology;

#[path = "message_logging/static_id_list.rs"]
mod static_id_list;

#[path = "message_logging/rule_metadata_garden.rs"]
mod rule_metadata_garden;

#[path = "phase_diagnostics/debug_prelude_load.rs"]
mod debug_prelude_load;

#[path = "message_logging/ordinary_args_singular.rs"]
mod ordinary_args_singular;

#[path = "message_logging/ordinary_key_spelling.rs"]
mod ordinary_key_spelling;

#[path = "phase_diagnostics/memory_garden.rs"]
mod memory_garden;

#[path = "message_logging/immediate_deny_reason.rs"]
mod immediate_deny_reason;
#[path = "message_logging/operator_dispatch.rs"]
mod operator_dispatch;

#[path = "message_logging/empty_message_reconcile.rs"]
mod empty_message_reconcile;

#[path = "message_logging/deny_capture_expansion.rs"]
mod deny_capture_expansion;
#[path = "message_logging/operator_rendering.rs"]
mod operator_rendering;
#[path = "message_logging/secaction_numeric_boundary.rs"]
mod secaction_numeric_boundary;
#[path = "message_logging/skip_after_debug.rs"]
mod skip_after_debug;

#[path = "message_logging/multimatch_round_messages.rs"]
mod multimatch_round_messages;
#[path = "message_logging/terminal_percent.rs"]
mod terminal_percent;

#[path = "message_logging/detector_round_lifetimes.rs"]
mod detector_round_lifetimes;

#[path = "message_logging/server_text.rs"]
mod server_text;
#[path = "message_logging/terminal_revision.rs"]
mod terminal_revision;
