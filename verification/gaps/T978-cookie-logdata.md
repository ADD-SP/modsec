# T978 — selected cookie value in retained logdata

- **Category/status:** compatibility discrepancy; bounded implementation and permanent regression present; independent review pending.
- **Original trigger:** public issue #527, comment 7741522142, at source revision `edcb332549fd47f7a313c30bfa972fb2d42d9b27`.
- **Scope:** ordinary selected `REQUEST_COOKIES.orchard` / `REQUEST_COOKIES:orchard` value projection in retained rule logdata. Does not change `SecCookieFormat` numeric loading or claim broader parsing/macro support.
- **Native reference:** local installed ModSecurity v3.0.17 public C++ API; synthetic label/value only (`orchard=peach`). No network traffic.
- **Reproduction:** `g++ -std=c++17 -Wall -Wextra -pedantic verification/gaps/T978-cookie-logdata.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t978-native && /tmp/t978-native`.
- **Observed:** native `load=1`; retained message contains `id=97801 data=value=peach`. Public rule is `SecRule REQUEST_METHOD "@streq GET"` with `logdata:'value=%{REQUEST_COOKIES.orchard}'`; transaction supplies only synthetic `Cookie: orchard=peach`.
- **Rust:** `cargo test -p modsec --test rule_messages retained_logdata_projects_selected_cookie_bytes --locked`. Checks both selector delimiters, duplicate labels (first resolver result), explicit empty and missing values; missing and empty each project empty bytes. Resolver failures remain errors. Byte storage remains `Cow`/byte based; no numeric cookie-format behavior changed.
- **Reduced case:** `REQUEST_COOKIES.orchard` -> `peach` in a single logged rule; source is embedded in the native reproduction above and Rust integration test.
- **Limitations:** native evidence here records only the ordinary dot selector with a single synthetic value. Colon, duplicates, missing/empty, and caller-label behavior are Rust regression coverage, not claims of native equivalence. No broad parser or unsupported-expression behavior is asserted. No personal data, credentials, sessions, or attack inputs.
