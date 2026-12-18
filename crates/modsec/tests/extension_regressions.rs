//! Grouped host extension, transaction lifecycle, and observation regressions.

#[path = "grouped_sources/custom_actions.rs"]
mod custom_actions;
#[path = "grouped_sources/custom_collection_count.rs"]
mod custom_collection_count;
#[path = "grouped_sources/custom_count_operator.rs"]
mod custom_count_operator;
#[path = "grouped_sources/custom_extensions.rs"]
mod custom_extensions;
#[path = "grouped_sources/extension_composition.rs"]
mod extension_composition;
#[path = "grouped_sources/fallible_variable.rs"]
mod fallible_variable;
#[path = "grouped_sources/file_loader_configured_registration.rs"]
mod file_loader_configured_registration;
#[path = "grouped_sources/name_resolution.rs"]
mod name_resolution;
#[path = "grouped_sources/registered_variable_logdata.rs"]
mod registered_variable_logdata;
#[path = "grouped_sources/typed_failures.rs"]
mod typed_failures;

// Observer contracts and host transaction lifecycle share the extension test binary.
#[path = "grouped_sources/host_lifecycle/action_api.rs"]
mod action_api;
#[path = "grouped_sources/action_failure_observer.rs"]
mod action_failure_observer;
#[path = "grouped_sources/host_state_observer.rs"]
mod host_state_observer;
#[path = "grouped_sources/host_lifecycle/late_action_request_view.rs"]
mod late_action_request_view;
#[path = "grouped_sources/observer_message_bytes.rs"]
mod observer_message_bytes;
#[path = "grouped_sources/observer_tx_assignment.rs"]
mod observer_tx_assignment;
#[path = "grouped_sources/phase_call_observer.rs"]
mod phase_call_observer;
#[path = "grouped_sources/phase_observer_context.rs"]
mod phase_observer_context;
#[path = "grouped_sources/rule_observer_context.rs"]
mod rule_observer_context;
#[path = "grouped_sources/host_lifecycle/transaction_api_contracts.rs"]
mod transaction_api_contracts;

#[path = "grouped_sources/borrowed_garden_composition.rs"]
mod borrowed_garden_composition;

#[path = "grouped_sources/trim_observer.rs"]
mod trim_observer;
