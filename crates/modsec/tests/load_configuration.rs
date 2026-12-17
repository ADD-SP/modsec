// Shared integration target for related public load/configuration API tests.
// Keep modules separate so cases remain independently selectable by full name.
#[path = "load_configuration_cases/composed_sources.rs"]
mod composed_sources;
#[path = "load_configuration_cases/load_sources.rs"]
mod load_sources;

// Related standalone configuration, include, and source-range suites share this
// binary while retaining their original module names and selectable test paths.
#[path = "final_unterminated_continued_action.rs"]
mod final_unterminated_continued_action;
#[path = "load_error_ranges.rs"]
mod load_error_ranges;
#[path = "load_syntax.rs"]
mod load_syntax;
#[path = "memory_include.rs"]
mod memory_include;
#[path = "memory_source.rs"]
mod memory_source;
#[path = "source_map.rs"]
mod source_map;
#[path = "t1403_shared_config.rs"]
mod t1403_shared_config;
#[path = "terminal_unfinished_chain.rs"]
mod terminal_unfinished_chain;
