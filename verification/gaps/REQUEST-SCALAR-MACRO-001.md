# REQUEST-SCALAR-MACRO-001

- Category: semantic compatibility gap
- Status: implemented locally; independent review and merge-time verification pending
- Scope: ordinary, non-chain TX setvar macro expansion for REQUEST_URI_RAW, QUERY_STRING, and REQUEST_PROTOCOL; query omission behavior.
- Discovery: T-544 / PR #329, baseline implementation at 5c34ecf94172beec0e865cb72cec19777a67e943.
- Expected and measured native behavior: ModSecurity v3.0.17 expands /p%2F?x=a+b, x=a+b, and HTTP/2.0 for the respective values from a GET /p%2F?x=a+b request with protocol 2.0. The query is retained byte-for-byte (including + and %2F); raw URI retains its query delimiter and encoding. Case-insensitive macro spellings are accepted. A URI without ? has an empty QUERY_STRING. Explicit empty protocol yields HTTP/; missing protocol is not equivalent to empty protocol.
- Evidence: native public API report and reproducibility bundle 1d53f61f-d2fc-447d-8ba3-84e37c9d6bf7, from installed unmodified v3.0.17. Reported 56 loaded cases; ordinary predicates reached in individually isolated rulesets. Exact input and environment are documented in the artifact and PR discussion.
- Fix: use request-backed borrowed bytes for raw URI/query and construct the protocol prefix plus borrowed version bytes. Missing request/protocol remains a typed error; absent query on an existing request now expands as empty bytes. Regression checks exact assigned bytes and a subsequent TX:query predicate.
- Limits: Native processURI requires a protocol string; the recorded no-URI-call case does not establish native behavior for an absent protocol. No compatibility claim is made for that case. Direct native target behavior is covered by the evidence report. No parser broadening or malformed-target conclusion is claimed.
- Discovery SHA: 5c34ecf94172beec0e865cb72cec19777a67e943.

## T-619 extension: REQUEST_LINE and REQUEST_URI assignments

- Scope: ordinary non-chain `TX` assignment expansion of `REQUEST_LINE` and `REQUEST_URI`, with later `TX` predicate reachability, explicit request-line precedence, missing protocol errors, and reuse isolation.
- Implementation: REQUEST_URI uses the existing variable resolver's URI decoding over the complete target, retaining the simple query. REQUEST_LINE uses supplied line bytes unchanged; otherwise it synthesizes `METHOD SP target SP HTTP/` plus the supplied version. Missing request context or protocol is an error, not an empty value.
- Regression: `crates/modsec/tests/setvar_request_macros.rs::request_line_and_decoded_uri_macros_feed_later_tx_predicates_and_are_isolated`; ordinary synthetic `/fruit?ripe=1` input only. Test command: `cargo test -p modsec --test setvar_request_macros --locked` (5 passed).
- Native v3.0.17 confirmation: pending independent native public-API probe. No compatibility claim for absent protocol, unusual encodings/targets, or unrepresentable native inputs. The prior evidence above covers only the REQUEST_URI_RAW/QUERY_STRING/REQUEST_PROTOCOL scope.
