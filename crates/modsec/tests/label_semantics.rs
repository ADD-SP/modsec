// Related synthetic label/operator and transformation API tests share one
// integration-test executable. Each source remains a module so existing test
// names and module-qualified filters remain selectable.
#[path = "labels/ip_match.rs"]
mod ip_match;
#[path = "labels/phrase_inline.rs"]
mod phrase_inline;
#[path = "labels/comment_transformations.rs"]
mod comment_transformations;
#[path = "labels/ordinary_transformations.rs"]
mod ordinary_transformations;
#[path = "labels/empty_operator_metadata.rs"]
mod empty_operator_metadata;
#[path = "labels/tx_transformations.rs"]
mod tx_transformations;
#[path = "labels/tx_regex_numeric.rs"]
mod tx_regex_numeric;
#[path = "labels/numeric_dynamic_operands.rs"]
mod numeric_dynamic_operands;
