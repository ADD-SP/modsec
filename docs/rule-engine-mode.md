# Rule engine mode

`Engine::load` follows ModSecurity 3.0.17's rules-loading default: if the
combined rule stream contains no `SecRuleEngine` directive, rules run in
DetectionOnly mode. Matching rules, TX changes, and messages remain observable,
but disruptive actions do not intervene. Declare `SecRuleEngine On` when
blocking behavior is intended, or `Off` to skip rule evaluation. If repeated
directives occur, the final directive determines the effective mode.

The regression `omitted_engine_mode_defaults_to_detection_only_and_keeps_effects_scoped`
checks the omitted and explicit-On cases, a TX write read by a later rule,
status, retained messages, and a fresh nonmatching transaction. A paired native
v3.0.17 probe is recorded in `verification/gaps/SECRULE-ENGINE-OMITTED-001.md`.

Hosts can inspect the transaction-owned effective setting without mutating it
through `Transaction::rule_engine_mode()`. It returns the typed
`RuleEngineMode` at construction and after processing phases. This reports the
actual current transaction value, not merely the shared ruleset configuration.
The regression `host_readback_reports_transaction_owned_startup_mode_across_phases`
compares explicit DetectionOnly with the otherwise identical omitted-setting
control in interleaved synthetic fruit transactions, checks phase 1 and phase
2 readback, and verifies retained messages stay transaction-local.
