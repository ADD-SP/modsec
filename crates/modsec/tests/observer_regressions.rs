//! Grouped observer regressions; modules retain individually selectable tests.

#[path = "grouped_sources/action_failure_observer.rs"]
mod action_failure_observer;
#[path = "grouped_sources/host_state_observer.rs"]
mod host_state_observer;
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

// Host action callbacks and transaction lifecycle API contracts share this binary.
#[path = "grouped_sources/host_lifecycle/action_api.rs"]
mod action_api;
#[path = "grouped_sources/host_lifecycle/late_action_request_view.rs"]
mod late_action_request_view;
#[path = "grouped_sources/host_lifecycle/transaction_api_contracts.rs"]
mod transaction_api_contracts;
