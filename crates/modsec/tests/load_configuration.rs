// Shared integration target for related public load/configuration API tests.
// Keep modules separate so cases remain independently selectable by full name.
#[path = "load_configuration_cases/composed_sources.rs"]
mod composed_sources;
#[path = "load_configuration_cases/load_sources.rs"]
mod load_sources;
