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
