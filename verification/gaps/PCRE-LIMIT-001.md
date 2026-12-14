# PCRE limit directives: backend enforcement boundary

- **Category/status:** compatibility difference; open (partial support).
- **Scope:** `SecPcreMatchLimit` and `SecPcreMatchLimitRecursion` configuration and regex execution.
- **Found on:** PR #195, initial implementation `585adbe0b9646134cca684015b4082a8ada2e432`.
- **Expected:** native ModSecurity v3.0.17 validates these directives; the recursion directive is ignored at runtime. Match-limit behavior is enforced by the reference.
- **Implemented:** positive match limits up to 10,000,000 are scoped to immutable rulesets and imposed on static expressions at compile time with PCRE2's built-in pattern option. Default is 1000. Recursion values are syntax/value validated but intentionally have no runtime effect, matching native's ignored setting.
- **Known remaining range:** this safe backend has no match-context setter, so values above 10,000,000 are rejected instead of accepted; dynamically compiled expressions and raising limits are not supported. This is not full compatibility.
- **Evidence/commands:** targeted tests in `crates/modsec`; `cargo test --workspace --locked`; `cargo clippy --workspace --all-targets --locked -- -D warnings`. Only ordinary benign label regex inputs; no CRS transactions or resource stress.
- **Reproduction:** load configurations containing the directives and compile/match ordinary label regex rules using public API. Related implementation and regression tests are on PR #195.
- **Status:** open pending broader native comparison and completion of unsupported ranges.
