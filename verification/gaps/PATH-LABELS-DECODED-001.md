# PATH-LABELS-DECODED-001

- Category: behavior difference / feature completion
- Status: addressed in implementation; independent comparison pending
- Scope: ordinary request-target path labels only
- Evidence source: local unmodified ModSecurity v3.0.17 source, `src/transaction.cc` lines 357-363 and 393-403. `processURI` removes the raw query, URI-decodes the remaining path into `path_info`, stores it for `PATH_INFO` and `REQUEST_FILENAME`, and derives basename after the final slash or backslash only when nonempty.
- Reproduction: `GET /fruit%20basket/apple%20pie?q=x%20y` (synthetic bytes, in memory).
- Rust regression: `crates/modsec/tests/request_variable_rules.rs::decoded_path_labels_exclude_query_and_keep_raw_uri_path_distinct` asserts decoded filename/basename, raw path and raw URI, plus missing basename for root/trailing separator.
- Unsupported/unverified: malformed escape handling, absolute-form targets, unusual encodings, and filesystem mapping. No filesystem is consulted.
- Native public-API runtime result and independent review are pending; source inspection is not presented as runtime conformance evidence.
