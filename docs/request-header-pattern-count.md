# Counting pattern-selected request headers

`&REQUEST_HEADERS:/pattern/` and `&REQUEST_HEADERS_NAMES:/pattern/` count physical request-header occurrences whose names match the slash-delimited selector. Matching follows the ordinary selector's case-insensitive default and inline PCRE modifiers. Duplicate matching fields count separately; field values do not affect a name-family count. A selector with no matching field, an absent header collection, and a fresh transaction with no such field each count as zero. Literal keyed selectors retain their existing behavior.

`MATCHED_VAR_NAME` reports the regex form (`REQUEST_HEADERS:regex(pattern)` or `REQUEST_HEADERS_NAMES:regex(pattern)`) separately from the numeric `MATCHED_VAR`. This change is limited to ordinary request-header count selectors; response behavior and other count families are unchanged.

Regression: `cargo test -p modsec --test request_count headers::ordinary_request_header_pattern_counts_physical_occurrences_and_metadata --locked`.
