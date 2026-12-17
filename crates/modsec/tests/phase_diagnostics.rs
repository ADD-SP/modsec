// Related phase outcomes and diagnostic logging integration tests share one
// process to avoid redundant linking while remaining individually selectable.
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
