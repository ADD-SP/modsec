# SETVAR-HEADER-DUPLICATE-001

- **Category/status:** semantic difference; fixed in PR #131, pending independent re-verification.
- **Scope:** `%{REQUEST_HEADERS.<name>}` lookup when repeated request fields match case-insensitively.
- **Found on:** `94746c6f4aae755edc110123a34faab7db71a3df`.
- **Expected (pinned native 3.0.17):** selects the later matching field in the public transaction API setup below.
- **Actual before fix:** Rust macro expansion selected first matching field; unrelated `REQUEST_HEADERS:<name>` multivalue resolution preserves all matches in order.

## Reproduction

Load through native `RulesSet::loadFromUri` and run a public `Transaction`: 

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,setvar:TX.color=%{REQUEST_HEADERS.X-Color}"
SecRule TX:color "@streq blue" "id:2,phase:1,deny,status:423"
SecRule TX:color "@streq red" "id:3,phase:1,deny,status:424"
```

Add `X-Color: blue`, then `x-color: red`; `load=3`, intervention status `424`. This demonstrates later-value selection for this alternate-case duplicate setup only. The cited native probe did not establish same-case duplicates, reversed order, missing versus present-empty, or case-insensitive name matching as a separate lookup property; those native semantics remain unestablished. See PR #131 comment 7709084738 for the full probe details and explicit limitations. Native version: `pkg-config --modversion modsecurity` = `3.0.17`. The probe uses synthetic color headers and no network.

The Rust permanent regression is `duplicate_header_macro_uses_last_case_insensitive_value_without_changing_collection_rules` in `crates/modsec/tests/setvar_request_macros.rs`, with same-case, alternate-case and reversed ordering, and `sec_rule_setvar_header_macro_uses_same_last_duplicate_lookup` covers SecRule. It asserts last-match macro behavior on fresh transactions. Existing multivalue behavior remains tested by `borrowed_header_collection_and_keyed_selector_match_duplicates_and_bytes`.

## Fix / verification

Macro-only lookup now scans borrowed request headers in reverse order using ASCII-case-insensitive name matching. It does not alter general `RequestVariables` multivalue semantics. Fix revision: `94b282bdc3803e847bbe257e6c68e2b9ba5265e3`. Independent re-verification of this fix remains pending. `cargo test --workspace --locked`, Clippy with warnings denied, and nightly fmt passed on that fix revision.
