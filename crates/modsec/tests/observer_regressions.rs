//! Grouped observer regressions; modules retain individually selectable tests.

#[path = "action_failure_observer.rs"]
mod action_failure_observer;
#[path = "host_state_observer.rs"]
mod host_state_observer;
#[path = "observer_message_bytes.rs"]
mod observer_message_bytes;
#[path = "observer_tx_assignment.rs"]
mod observer_tx_assignment;
#[path = "phase_call_observer.rs"]
mod phase_call_observer;
#[path = "phase_observer_context.rs"]
mod phase_observer_context;
#[path = "rule_observer_context.rs"]
mod rule_observer_context;
