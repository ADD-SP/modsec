# SETVAR-HEADER-DUPLICATE-001

- **Category/status:** semantic difference; fixed in PR #131, pending independent re-verification.
- **Scope:** `%{REQUEST_HEADERS.<name>}` lookup when repeated request fields match case-insensitively.
- **Found on:** `94746c6f4aae755edc110123a34faab7db71a3df`.
- **Expected (pinned native 3.0.17):** selects the later matching field in the public transaction API setup below.
- **Actual before fix:** Rust macro expansion selected first matching field; unrelated `REQUEST_HEADERS:<name>` multivalue resolution preserves all matches in order.

## Native public-API harness and observations

Native harness/reproduction: temporary C++ source `/tmp/probe.cpp`, compiled
against the unmodified installed library with
`g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe`;
verify the reference with `pkg-config --modversion modsecurity` (3.0.17).
The harness uses public `ModSecurity`, `RulesSet::loadFromUri`, and `Transaction`
APIs (`processConnection`, `processURI`, `addRequestHeader`,
`processRequestHeaders`, `intervention`), loads each ruleset, and selects macro
values only by a later SecRule intervention. Each case is a fresh transaction;
headers are synthetic and addresses documentation-range. No listener or live
network is involved. Raw outcomes:

    load=4
    missing rc=1 intervention=0 status=0 rules=
    present-empty rc=1 intervention=0 status=0 rules=
    alternate-case rc=1 intervention=1 status=424 rules=3,
    same-case rc=1 intervention=1 status=424 rules=3,
    reversed rc=1 intervention=1 status=423 rules=2,

For duplicate selectors, the ruleset was:

    SecRuleEngine On
    SecAction "id:1,phase:1,pass,nolog,setvar:TX.color=%{REQUEST_HEADERS.X-Color}"
    SecRule TX:color "@streq blue" "id:2,phase:1,deny,status:423"
    SecRule TX:color "@streq red" "id:3,phase:1,deny,status:424"

Alternate-case and same-case probes used blue then red and selected red;
reversing the values selected blue. Therefore later insertion was selected
in these tested duplicate setups. Missing and present-empty both resulted in
no intervention by themselves; this does not prove their expanded values are
equal, normalized, or otherwise identical. The selector only establishes
absence of those particular interventions. These probes do not establish
general header-name case behavior, arbitrary duplicate handling, or whether
missing/empty can be distinguished by another public observable.

The five cases are: no header; `X-Color:` with empty value; `x-color: red`
against a lowercase macro name; duplicate `X-Color: blue`, then
`x-color: red`; and those duplicates reversed. Missing and empty each produced
no intervention on this selector. This is not evidence their expanded values
are equal or normalized. The native C++ harness was ephemeral and is not
included in the repository; only the raw command/result record and cases are
retained. These observations do not prove behavior for other header names,
values, or forms.

## Earlier native reproduction


Load through native `RulesSet::loadFromUri` and run a public `Transaction`: 

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,setvar:TX.color=%{REQUEST_HEADERS.X-Color}"
SecRule TX:color "@streq blue" "id:2,phase:1,deny,status:423"
SecRule TX:color "@streq red" "id:3,phase:1,deny,status:424"
```

Add `X-Color: blue`, then `x-color: red`; the earlier public-API probe reported `load=3`, intervention status `424`. It corroborates later-value selection for that setup. See PR #131 comment 7709084738 for its full details.

The Rust permanent regression is `duplicate_header_macro_uses_last_case_insensitive_value_without_changing_collection_rules` in `crates/modsec/tests/setvar_request_macros.rs`, with same-case, alternate-case and reversed ordering, and `sec_rule_setvar_header_macro_uses_same_last_duplicate_lookup` covers SecRule. It asserts last-match macro behavior on fresh transactions. Existing multivalue behavior remains tested by `borrowed_header_collection_and_keyed_selector_match_duplicates_and_bytes`.

## Fix / verification

Macro-only lookup now scans borrowed request headers in reverse order using ASCII-case-insensitive name matching. It does not alter general `RequestVariables` multivalue semantics. Fix revision: `94b282bdc3803e847bbe257e6c68e2b9ba5265e3`. Independent re-verification of this fix remains pending. `cargo test --workspace --locked`, Clippy with warnings denied, and nightly fmt passed on that fix revision.
