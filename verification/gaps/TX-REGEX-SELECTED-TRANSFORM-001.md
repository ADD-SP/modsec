# Transformations on regex-selected TX text values

- **Category/status:** semantic difference, implemented and locally checked; independent review/reverification remains outstanding.
- **Scope:** phase-one assignment of the ordinary TX label `Apple`, followed by a name-regex selection of `TX:/^fruit_apple$/` with `@streq apple` under `t:lowercase` or `t:none`. This record does not claim compatibility for every operator, transform, target selector, or runtime error.
- **Reproduction/input:**
  ```apache
  SecRuleEngine On
  SecAction "id:98210,phase:1,setvar:TX.fruit_apple=Apple,pass,nolog"
  SecRule TX:/^fruit_apple$/ "@streq apple" "id:98211,phase:1,deny,status:421,t:lowercase"
  ```
  Negative control replaces `t:lowercase` with `t:none`.
- **Unmodified Rust observation:** at base `7b0d785c1f8151a72c24a41069ea2d02fb02c578`, `crates/modsec/src/evaluate.rs` supplied the selected stored value directly to `@streq`, bypassing rule transformations; the input is therefore a non-match (`Apple` != `apple`). This gap was fixed at `428b995c48af2d5b8e4d2d2ef40d192f030c0730` by transforming each selected value before evaluating its operator.
- **Unmodified public v3.0.17 observation:** local installed reference reports version `3.0.17` (`pkg-config --modversion modsecurity`). C++ public API probe at `verification/gaps/tx-selected-tx-transform-probe.cpp`, command `g++ -std=c++17 verification/gaps/tx-selected-tx-transform-probe.cpp -o /tmp/tx-selected-probe $(pkg-config --cflags --libs modsecurity) && /tmp/tx-selected-probe`: `t:lowercase loaded=2 headers=1 intervention=1 status=421`; `t:none loaded=2 headers=1 intervention=0 status=0`.
- **Rust result:** `cargo test -p modsec --test tx_regex_numeric --locked` includes the equivalent single-selected-value positive and negative controls, multiple selected-value controls, and assertions that transformed `MATCHED_VAR` provenance is visible later while original TX values remain unchanged. Repeated fresh transactions are exercised by the multi-value test.
- **Boundaries:** the native probe reports loading, request-header return, and intervention/status only; it does not establish native `MATCHED_VAR` observability or storage contents. No CRS, all-transform, all-operator, or general regex compatibility claim. Numeric selected-value behavior remains separately tested.
