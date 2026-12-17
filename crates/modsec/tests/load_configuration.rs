// Shared integration target for related public load/configuration API tests.
// Keep modules separate so cases remain independently selectable by full name.
#[path = "load_configuration_cases/composed_sources.rs"]
mod composed_sources;
#[path = "load_configuration_cases/load_sources.rs"]
mod load_sources;

// Related standalone configuration, include, and source-range suites share this
// binary while retaining their original module names and selectable test paths.
#[path = "configuration_loading/final_unterminated_continued_action.rs"]
mod final_unterminated_continued_action;
#[path = "configuration_loading/load_error_ranges.rs"]
mod load_error_ranges;
#[path = "configuration_loading/load_syntax.rs"]
mod load_syntax;
#[path = "configuration_loading/memory_include.rs"]
mod memory_include;
#[path = "configuration_loading/memory_source.rs"]
mod memory_source;
#[path = "configuration_loading/source_map.rs"]
mod source_map;
#[path = "configuration_loading/t1403_shared_config.rs"]
mod t1403_shared_config;
#[path = "configuration_loading/terminal_unfinished_chain.rs"]
mod terminal_unfinished_chain;
