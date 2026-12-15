# SECRULE-ENGINE-OMITTED-001

- Category: semantic difference.
- Status: implementation corrected; targeted local regression passes. Independent recheck pending.
- Scope: `SecRuleEngine` omitted from one combined rule stream; explicit modes and last declaration.
- Reference: locally installed, unmodified ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` => `3.0.17`).

## Paired synthetic observation

The native public C++ RulesSet/Transaction probe is `secrule-engine-omitted-native.cpp`;
its captured stdout is `secrule-engine-omitted-native.out`. A full reproducible native
probe archive from the participating measurement is evidence artifact
`12352e58-334e-444d-9708-8bbdcfc50728` (SHA-256
`bb879299b9567069ff9ba6433e83c02c7366470ea08ec1fbba54e072d7ad055f`); it includes
the unchanged v3.0.17 source-integrity record, synthetic rules/client, combined and
separate-load fixtures, commands, and raw output. Build/run the repository-local
focused probe:

```sh
g++ -std=c++17 verification/gaps/secrule-engine-omitted-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/se-mode
/tmp/se-mode
```

The full archived probe uses benign GET/URI predicates and `TX` fruit/color
set/readback, pass/status effects and retained messages, then a fresh HEAD miss.
On `/apple`, omitted and DetectionOnly retain rule messages `8101`–`8104`, expose
the TX readback, and do not intervene (status 200); On intervenes with status 429
after messages `8101`–`8103`; Off emits no messages and does not intervene. A
fresh miss has no messages/intervention. A single concatenated stream confirms
last-explicit-setting wins (`On` then `Off` is Off; `Off` then `On` is On), while
an absent later setting does not reset an earlier explicit mode. The artifact
also records a critical boundary: separate native `RulesSet::load` calls and
public `merge` preserve the first explicit mode, unlike a combined stream. Thus
absence is preserved distinctly from explicit DetectionOnly for composition.
This establishes omitted execution as DetectionOnly, not On.

Rust permanent test `omitted_engine_mode_defaults_to_detection_only_and_keeps_effects_scoped`
checks the corresponding omitted-mode outcome, TX value readback, both retained
messages and status via explicit On, plus a fresh POST miss with no TX leakage
or messages. Targeted command: `cargo test -p modsec --test phase1 omitted_engine_mode_defaults --locked`.

Limitations: benign synthetic fixtures only; no broad CRS compatibility claim.
Rust now has permanent omitted/On/Off/DetectionOnly, last-setting and absent
setting assertions in `phase1.rs`. Existing suite fixtures whose assertions
intend disruptive blocking now declare `SecRuleEngine On` explicitly; their
behavioral assertions were not weakened.
