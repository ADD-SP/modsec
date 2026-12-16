# Keyed header match-name behavior

For a direct keyed `REQUEST_HEADERS` or `RESPONSE_HEADERS` match, lookup remains case-insensitive, while `MATCHED_VAR_NAME` reports the retained physical header name spelling (for example, target `REQUEST_HEADERS:x-fruit-stand` matching `X-Fruit-Stand: apple` reports `REQUEST_HEADERS:X-Fruit-Stand`). This change is limited to direct keyed match context; it does not affect unkeyed traversal, macro interpolation priority, or host header representation.

Regression: `cargo test -p modsec --test keyed_header_matched_name` checks retained spelling, a different physical spelling, and a nonmatching value.
