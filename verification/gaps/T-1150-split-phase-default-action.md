# T-1150 — split phase operand before quoted default-action list

- Category: load compatibility gap; status: regression added, awaiting independent verification.
- Discovered on merged baseline `021e91f4322323232621ead4ead4be0bebe4078e`; source: independent post-merge comparison comments #7747945250 and #7748023829.
- Original exact fixture (LF, final LF, 268 bytes), SHA-256 `f96b20a8e60b08ba9dfd276a0c9ba345cc3719cf7de24dc0895c1022a9d519df`:

```apache
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:71101,phase:1,pass,log,msg:'late-default-match'"
SecRule REQUEST_HEADERS:X-Fruit "@streq APPLE" "id:71102,phase:1,pass,log,t:none,msg:'explicit-reset'"
SecDefaultAction phase:1 "pass,log,t:lowercase"
```

- Original native v3.0.17 accepted this exact byte sequence; native fresh transactions yielded message IDs `71101` for `aPpLe`, none for `pear`, and `71101,71102` for `APPLE`.
- Rust at the independent comparison revision rejected line 4 (`expected quoted argument at byte 0`), so there was no Rust transaction result on the original fixture. This is a load discrepancy, not an execution comparison.
- Author reproduction with installed, unmodified local v3.0.17: compiled a public-API C++ probe with `g++ -std=c++17 -lmodsecurity`; `RulesSet::load` returned 2 (success). With GET `/fruit/item`, X-Fruit values `aPpLe`, `pear`, `APPLE`, the observed message IDs were respectively `71101`, none, and `71101,71102`. Native matched-rule logs included `t:lowercase` for inherited rule 71101; `t:none` reset rule 71102 matched the uppercase input. This confirms effect as well as load acceptance for these labels.
- Rust regression: `cargo test -p modsec --test default_action_crs split_phase_default_loads_and_applies_transforms_with_reset_control --locked`. It covers the exact original declaration and outcomes, a minimized rule, whole-list quoted alternative retained elsewhere, and invalid neighbors/phases/actions. Fix is in the declaration-body lowering path using the existing generated action parser; it does not special-case inputs or silently skip syntax.
- Scope/limits: synthetic fruit labels only; phase 1, `pass,log`, lowercase inheritance and explicit `t:none` control. No enforcement or security setting changes. Independent review and current-head native revalidation remain outstanding.
