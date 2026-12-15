# Retained response-header metadata macros

At phase 3, ordinary logged rules can interpolate an explicitly selected response header in retained `msg`, `logdata`, and `tag` text using `%{RESPONSE_HEADERS:X-Fruit}`. The transaction must have response headers attached before `process_response_headers`; the member is resolved case-insensitively and its bytes are copied without text decoding. A missing header member projects as empty text. This does not provide wildcard or unsupported-variable fallback. Literal metadata remains literal, and a rule that does not match does not publish metadata.

Use only benign metadata such as a fruit label. This feature does not alter rule mode or security policy. See the phase-3 transaction API and `retained_metadata_interpolates_attached_response_header_member` regression.
