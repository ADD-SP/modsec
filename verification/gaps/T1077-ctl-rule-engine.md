# T1077 — transaction-local `ctl:ruleEngine` measurement (§5.5)

## Scope and evidence

This is the exact small synthetic rule fixture measured by the participating designer against unmodified local ModSecurity v3.0.17; it is not an independent Rust verification. Original report: artifact `6c1b8b6e-2914-471d-9a22-4fa7fa99f0c0`; inspectable source archive (including commands, environment and raw observations): `9ddf74db-27c9-4c24-b8d1-f1c2af143422`. No binaries are retained in this repository. Inputs use only synthetic fruit labels and offline local API calls; no live traffic, credentials, CRS scenarios or security testing.

Exact rule source: [`T1077-native-startup-fruit.conf`](T1077-native-startup-fruit.conf). The startup SecAction sets `tx.fruit=apple` and `ctl:ruleEngine=DetectionOnly`. For `/apple`, the phase-1 rule changes fruit to pear and has a synthetic deny/status; phase 2 changes it to plum and has another synthetic deny/status; phase 3 and logging observe plum. Rule IDs 82001–82005 identify those ordinary actions. These actions are inert observations through the local API, not an enforcement setup.

## Native observations

The measured `On` fixture intervened at phase 1 and the host stopped later request/response phases; `DetectionOnly` and the startup-control fixture retained the same ordered apple message IDs `[82001, 82002, 82003, 82004, 82005]`, with no intervention. The final TX fruit was plum. Banana transactions retained apple. A fresh transaction started in On even after a prior transaction used the control; an overlapping new transaction also started On. The shared `rules.m_secRuleEngine` remained On in the startup-control fixture. This was not a threaded stress test and does not claim full compatibility.

## Rust regression and reproduction

The permanent public API regression is [`crates/modsec/tests/ctl_rule_engine.rs`](../../crates/modsec/tests/ctl_rule_engine.rs); it loads the exact fixture, exercises phases 1, 2, 3 and 5, asserts all five rule IDs, checks repeated/interleaved transactions and confirms unknown values remain load errors. An ordinary control ruleset without the startup action still denies, distinguishing the mode override from default engine mode.

Commands from repository root:

```sh
cargo check -p modsec --locked
cargo test -p modsec --lib --locked
cargo test -p modsec --test ctl_rule_engine --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

Participating measurement inputs, provenance and observed outcomes are archived as above. The focused Rust test checks state transitions, not every public native log field; no standalone compatibility verdict or Gap closure is claimed.

## Participating-design public getter measurement

The following paired measurement extends the scope above and is **participating-design native evidence**, not independent verification of the Rust change. Complete reproducible report and archived raw observations: artifact `66f8eb32-d297-4ef2-b1f2-cc136eed71db` (Swarm artifact store). It includes the exact C++17 source/commands, five-rule fixture, omitted-setting control, environment, raw stdout/stderr, repeat check, and source/license/advisory notes. The installed unmodified public v3.0.17 `Transaction::getRuleEngineState()` was used; no source patch or instrumentation. Rust getter/test correspondence is documented in `ENGINE-MODE-READBACK-001.md`.

Both configurations loaded five rules. In fresh transactions, the native getter returned `EnabledRuleEngine` (integer 1) before phase 1. For restricted startup `ctl:ruleEngine=DetectionOnly`, it returned `DetectionOnlyRuleEngine` (2) after phase 1 and phase 2; the otherwise identical omitted-setting control remained `EnabledRuleEngine` (1) at both checkpoints. Repeating the executable produced byte-identical stdout. This directly measures selected effective mode, unlike pass/log markers.

Retained-message check: four simultaneous live transactions (apple startup GET, pear omitted-setting POST, plum startup POST, lime omitted-setting GET) were advanced interleaved. Phase-1 order was apple, pear, plum, lime; phase-2 order pear, apple, lime, plum. All were enumerated again after completion alongside fresh mango startup GET and melon omitted-setting POST transactions. Each retained object kept its own mode and ordered message IDs/labels/data; no cross-transaction message-list mixing was observed. Same-method cases intentionally share identical message payloads, so this is list membership/order isolation, **not native message-pointer identity**. Fruit labels identify host-owned test cases, not message payload content or synthetic transaction IDs.

Limits: benign offline synthetic GET/POST calls using URI `/fruit`; no request headers/body, enforcement or intervention testing, audit sink, override testing, alternative modes, unsupported/error inputs, later response phases, concurrency, CRS, or broad compatibility claim. Raw callback warnings were preserved but not used to infer mode or message membership. Unknown getter enum values must remain explicitly unmapped by the Rust API. No security test, external traffic, or attempt to disable rules was performed.
