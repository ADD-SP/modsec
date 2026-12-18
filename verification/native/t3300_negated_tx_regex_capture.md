# T-3300: negated TX regex selector capture probe

## Scope and provenance

Rust checkout tested: `0f8b0c69a91bc44e215c2b8bf6cca96e69818f3c` (before this test-only regression commit). Native reference: installed ModSecurity `3.0.17`, confirmed with `pkg-config --modversion modsecurity`; reference source is the unmodified installation under `/usr/local`. No archived client or paired artifact was restored or used. Both engines received the same inline rules and synthetic `GET /` request; no external traffic was sent.

## Input

```apache
SecRuleEngine On
SecAction "id:9300,phase:1,pass,nolog,setvar:TX.fruit_apple=apple,setvar:TX.fruit_pear=pear"
SecRule TX:/^fruit_/ "!@rx ^(kiwi)$" "id:9301,phase:1,pass,log,capture,msg:'negated selector',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}|%{TX.0}|%{TX.1}',setvar:TX.selected=%{MATCHED_VAR_NAME}"
SecRule TX:selected "@streq TX:fruit_pear" "id:9303,phase:2,pass,log,msg:'selected witness'"
```

The Rust public-library regression is `tx_regex_numeric::negated_pattern_selected_tx_regex_capture_probe_fruit` in `label_semantics`; it asserts the selected name/value and logdata, no `TX.1` capture, and phase-2 readback witness.

The fresh native public C++ client is `verification/native/t3300_negated_tx_regex_capture.cpp`. Reproduce with:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/native/t3300_negated_tx_regex_capture.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t3300_native
/tmp/t3300_native
```

## Results

Rust command on the base SHA: `cargo test -p modsec --test label_semantics negated_pattern_selected_tx_regex_capture_probe_fruit -- --nocapture` — passed (1 selected, 175 filtered). Rust phase-1 logdata was `TX:fruit_pear|pear||`; `TX.selected` read back as `TX:fruit_pear`; `TX.1` was absent; phase-2 witness rule 9303 matched.

Native output for rule 9301 reported the same selected variable `TX:fruit_pear`, value `pear`, and data `TX:fruit_pear|pear||`; phase-2 rule 9303 also matched. Native unique transaction ID is nondeterministic and omitted from comparison. The compared observable selector/context/capture/readback behavior showed no gap for this case.

Limit: this was a single ordinary fruit-label case, not a survey of selector variants. No production code changed; no unsafe/FFI scope was modified.
