//! Integration coverage for setvar macro expansion across request and response contexts.

#[path = "setvar_macros/destination_macro.rs"]
mod destination_macro;
#[path = "setvar_macros/path_macros.rs"]
mod path_macros;
#[path = "setvar_macros/request_macros.rs"]
mod request_macros;
#[path = "setvar_macros/response_macros.rs"]
mod response_macros;

#[path = "setvar_macros/expanded_destination.rs"]
mod expanded_destination;
