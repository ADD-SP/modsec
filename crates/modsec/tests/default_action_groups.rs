//! Shared integration-test binary for default-action and phase-selection regressions.
//! Each module remains independently selectable by its original test name.

#[path = "default_action_groups/default_action_crs.rs"]
mod default_action_crs;
#[path = "default_action_groups/default_action_setvar.rs"]
mod default_action_setvar;
#[path = "default_action_groups/default_transform_phase_selection.rs"]
mod default_transform_phase_selection;
#[path = "default_action_groups/implicit_phase_default_transform.rs"]
mod implicit_phase_default_transform;
#[path = "default_action_groups/late_default.rs"]
mod late_default;

#[path = "default_action_groups/implicit_transform_action.rs"]
mod implicit_transform_action;

#[path = "default_action_groups/implicit_metadata.rs"]
mod implicit_metadata;

#[path = "default_action_groups/terminal_numeric_metadata.rs"]
mod terminal_numeric_metadata;

#[path = "default_action_groups/executable_block_allow.rs"]
mod executable_block_allow;

#[path = "default_action_groups/multimatch_spelling.rs"]
mod multimatch_spelling;
#[path = "default_action_groups/rule_engine_control.rs"]
mod rule_engine_control;

#[path = "default_action_groups/inherited_block_pair.rs"]
mod inherited_block_pair;
