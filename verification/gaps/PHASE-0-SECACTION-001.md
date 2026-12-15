# PHASE-0-SECACTION-001: numeric phase-zero SecAction lacks explicit lifecycle support

- Category: functional gap; status: implementation added, pending independent review and retest.
- Scope: numeric `phase:0` `SecAction` execution at an explicit synchronous connection-stage call, including ordinary pass/log and transaction-local TX writes visible to subsequent stages.
- Discovered on: installed unmodified ModSecurity v3.0.17 public API, measured by participating designer agent-3015. Rust baseline: task checkout `ae9e28ac6c2909358b5487ca6762d363816db3eb`.

## Reference evidence

The preserved native harness is artifact `adaff098-4e3d-493d-a0bf-973beb18e339` (SHA-256 `0aa38d94bcbaa0613fdc764998e6daef6165db12bed5feee2d324be375092b0f`), directory `phase0-native`; its `README.md`, `reproduce.sh`, `client.cpp`, fixtures, raw `*.out`, assertions, and `environment.txt` document exact setup and commands. It uses the installed local public API, synthetic fruit labels, no network, and the unmodified v3.0.17 shared library (SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`).

Observed: the ordinary `SecAction "id:124120,phase:0,pass,log,msg:'fruit-marker',logdata:'fruit=pear'"` loads and produces its callback and retained message at `processConnection`, not at construction, URI or phase 1. Numeric phase 1 and omitted phase produce no marker at connection and execute at request headers. In the full phase-zero fixture, TX.fruit set to `pear` at connection is read by a phase-1 rule and a phase-2 rule. The marker and state behavior repeats in two fresh transactions from the same ruleset. Omitted `SecAction` phase is phase 1. Phase 6 and named `phase:connection` were rejected. Native `RuleMessage.getPhase()` reports `-1` for phase-zero messages; actual execution stage was established by before/after lifecycle snapshots, not that getter.

The native harness covered 11 exact fixture outcomes, 9 accepted configurations x 2 fresh transactions, and 2 rejected configurations. Limits: no Rust behavior was measured by the designer; native repeated-stage calls, concurrent execution, disruptive actions, persistence, includes, defaults, alternate engine modes and phase-zero header inputs were not covered. Do not generalize those observations beyond the listed cases.

## Rust regression and implementation

`crates/modsec/tests/connection_phase.rs` asserts phase-zero literal `TX.fruit=pear` is absent at construction, visible after `process_connection`, and readable by phase 1; fresh transaction isolation; repeated call idempotence; phase-1 default for omitted SecAction phase; rejection of phase zero on SecRule; and typed rejection when connection processing follows request headers. Feature code is in PR commits; record independent review/retest and any remaining limitations here before closing.
