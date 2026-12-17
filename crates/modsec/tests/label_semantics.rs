// Related synthetic label/operator and transformation API tests share one
// integration-test executable. Each source remains a module so existing test
// names and module-qualified filters remain selectable.
#[path = "labels/comment_transformations.rs"]
mod comment_transformations;
#[path = "labels/empty_operator_metadata.rs"]
mod empty_operator_metadata;
#[path = "labels/ip_match.rs"]
mod ip_match;
#[path = "labels/numeric_dynamic_operands.rs"]
mod numeric_dynamic_operands;
#[path = "labels/ordinary_transformations.rs"]
mod ordinary_transformations;
#[path = "labels/phrase_inline.rs"]
mod phrase_inline;
#[path = "labels/tx_regex_numeric.rs"]
mod tx_regex_numeric;
#[path = "labels/tx_transformations.rs"]
mod tx_transformations;

// Related operator, transformation and resource-file regressions share this
// executable while retaining module-qualified individual test selection.
#[path = "bare_streq_native_matrix.rs"]
mod bare_streq_native_matrix;
#[path = "dynamic_string_operands.rs"]
mod dynamic_string_operands;
#[path = "js_decode_fruit_headers.rs"]
mod js_decode_fruit_headers;
#[path = "libinjection_operators.rs"]
mod libinjection_operators;
#[path = "pcre_limits.rs"]
mod pcre_limits;
#[path = "phrase_files.rs"]
mod phrase_files;
#[path = "phrase_resource_receipts.rs"]
mod phrase_resource_receipts;
#[path = "unicode_map.rs"]
mod unicode_map;
#[path = "t1811_string_operand_fixtures.rs"]
mod t1811_string_operand_fixtures;
#[path = "unconditional_match.rs"]
mod unconditional_match;
#[path = "capture.rs"]
mod capture;
#[path = "rx_global.rs"]
mod rx_global;
