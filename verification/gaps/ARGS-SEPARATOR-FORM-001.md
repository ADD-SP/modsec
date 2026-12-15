# ARGS-SEPARATOR-FORM-001

- Category: semantic difference (confirmed against local upstream reference)
- State: fixed in this PR; independent verification pending
- Scope: automatic `application/x-www-form-urlencoded` request-body argument ingestion only
- Discovery revision: `cb9ab3c99dc37e983d3179d7fd60bac5f0d9ad48`
- Input: synthetic public-API transaction `POST /labels`, Content-Type `application/x-www-form-urlencoded`, body bytes `fruit=pear:color=green`; rule `SecRule ARGS:color "@streq green" "id:717002,phase:2,deny,status:409"`.
- Control: same transaction and rule without `SecArgumentSeparator :`.
- Reference: unmodified local ModSecurity 3.0.17, checked by `pkg-config --modversion modsecurity` (3.0.17) and C++ public API (`ModSecurity`, `RulesSet`, `Transaction::processConnection/processURI/addRequestHeader/processRequestHeaders/appendRequestBody/processRequestBody/intervention`). Executable probe: `/tmp/separator` built from `/tmp/separator.cpp` with `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`.
- Observed: default `&` configuration produced no intervention; explicit `:` configuration produced intervention status 409. These observations distinguish separator behavior on this input; they are not a claim of complete log/message parity.
- Rust prior behavior: configured separator affected query parsing but automatic form ingestion used `parse_form`'s fixed `&` delimiter, so this body did not expose `ARGS:color`.
- Fix: internal form parser accepts configured byte for actual automatic URLENCODED ingestion; public `parse_form` remains ampersand-default; query code, processor selection, phase gates and host-supplied parsed argument path remain unchanged.
- Regression inputs: `crates/modsec/tests/request_fields.rs::{configured_separator_splits_automatic_urlencoded_body_without_changing_defaults,configured_body_separator_boundary_and_nonmatching_controls,sec_argument_separator_changes_query_splitting_only}`.
- Evidence limitations/omissions: reference probe only observes intervention and status, not native matched rule ID, all logs/messages, or every variable value. Query same-input equivalent is covered by existing Rust query behavior tests, not included in the recorded native probe. No traffic, user data, other body processors, selectors, caps, or actions were tested.
- Reproduction: `cargo test --workspace --locked`; compile/run probe against local `/usr/local` v3.0.17 as described above.
