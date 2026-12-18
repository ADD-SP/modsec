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
#[path = "labels/bare_streq_native_matrix.rs"]
mod bare_streq_native_matrix;
#[path = "labels/capture.rs"]
mod capture;
#[path = "labels/dynamic_string_operands.rs"]
mod dynamic_string_operands;
#[path = "labels/js_decode_fruit_headers.rs"]
mod js_decode_fruit_headers;
#[path = "labels/libinjection_operators.rs"]
mod libinjection_operators;
#[path = "labels/pcre_limits.rs"]
mod pcre_limits;
#[path = "labels/phrase_files.rs"]
mod phrase_files;
#[path = "labels/phrase_resource_receipts.rs"]
mod phrase_resource_receipts;
#[path = "labels/rx_global.rs"]
mod rx_global;
#[path = "labels/t1811_string_operand_fixtures.rs"]
mod t1811_string_operand_fixtures;
#[path = "labels/unconditional_match.rs"]
mod unconditional_match;
#[path = "labels/unicode_map.rs"]
mod unicode_map;

#[path = "labels/whole_tx.rs"]
mod whole_tx;

#[path = "labels/tx_pattern_order.rs"]
mod tx_pattern_order;

#[path = "labels/tx_pattern_exclusion.rs"]
mod tx_pattern_exclusion;

#[path = "labels/tx_label_spelling.rs"]
mod tx_label_spelling;
#[path = "labels/tx_mixed_projection.rs"]
mod tx_mixed_projection;

#[path = "labels/tx_dot_exclusion.rs"]
mod tx_dot_exclusion;

#[path = "labels/tx_bare_query_exclusion.rs"]
mod tx_bare_query_exclusion;
#[path = "labels/tx_positive_union.rs"]
mod tx_positive_union;
#[path = "labels/tx_union_capture.rs"]
mod tx_union_capture;

#[path = "labels/constant_operators.rs"]
mod constant_operators;

#[path = "labels/pcre_status.rs"]
mod pcre_status;

#[path = "labels/geo_lookup.rs"]
mod geo_lookup;

#[path = "labels/body_geo_safety.rs"]
mod body_geo_safety;
