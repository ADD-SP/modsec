# REQUEST-BODY-NO-FILES-LIMIT-001 — native processor scope differs from current Rust slice

- **Category/status:** semantic difference; intentionally documented and bounded in first-stage implementation.
- **Affected scope:** `SecRequestBodyNoFilesLimit` with ordinary/default body versus URLENCODED and other processors.
- **Found on:** T-192 implementation at current PR head (see associated PR).
- **Reference evidence:** unmodified v3.0.17 `src/transaction.cc` request-body phase. It checks total buffered bytes for WWWFormUrlEncoded, JSON, and XML; multipart uses parser-computed non-file byte length; the ordinary/default path has no such check. Check is strict greater-than and sets `REQBODY_ERROR` and `INBOUND_DATA_ERROR`; an exceeded cap skips URLENCODED/JSON/XML parsing.
- **Rust scope:** `SecRequestBodyNoFilesLimit` applies to the supported URLENCODED and plain/default body paths using the existing `BodyPolicy`, with the effective limit being the smaller nonzero body/no-files limit. Explicit unsupported content types do not receive the additional cap. This deliberately supports plain text with semantics different from native; JSON/XML/multipart processors and native error variables/log text are outside this slice.
- **Regression coverage:** `non_file_limit_caps_urlencoded_and_plain_bodies_but_not_other_processors`, `no_files_limit_zero_disables_only_the_additional_cap`, `no_files_limit_uses_strict_boundary_and_respects_engine_modes`, and `invalid_no_files_limit_values_fail_loading`.
- **Evidence boundary:** native source inspected and `modsec-rules-check` accepts the intact recommended config; the Rust API's benign runtime matrix is covered by tests. No claim of processor parity beyond the checked behavior, and no live requests.
