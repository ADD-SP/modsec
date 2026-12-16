# COMPOSED-ORDINARY-SOURCES-001 — ordered defaults in ordinary source units

- Category: functionality / native semantic compatibility
- Status: implemented in PR; independent review and native evidence review pending
- Scope: opt-in `Engine::load_sources_composed` and configured variant; in-memory labeled units, phase-one `pass,log` defaults with lowercase/uppercase/trim/hexEncode, and ordinary phase-one rules. Includes and other repeated-load settings are explicitly out of scope.
- Discovery SHA: `354922f8b8b6224642ef30e0e1cdb72a062b910b`
- Fix SHA: pending follow-up checkpoint
- Pre-change behavior: ordinary `load_sources` combined the units and rejected duplicate default actions. The existing constrained method-unit composition route was separate.

## Evidence and tests

Native v3.0.17 repeated-load evidence is preserved in Designer artifact `bee5d23a-21ac-4284-b4fd-9428589427ec` (SHA-256 `7898dacb0db2cc6e9705a0816f4f4337a89facb89226c320a7e989ee0fe4ae15f`). Reported fixture observations: ordered uppercase/lowercase and reverse chains, repeated hex encoding, inheritance when a later unit omits a default, no clearing from explicit later pass/log, rule-local `t:none` reset, and duplicate rejection in joined/include controls. Artifact contains benign synthetic fruit inputs, client, raw outputs, and reproduction scripts; it is not Rust verification and does not establish blanket native load equivalence.

Rust regression command: `cargo test -p modsec --locked --test composed_sources`. The target exercises header and TX consumers, order-sensitive defaults, repeated encoding, local reset, fresh transactions, source attribution, empty units, duplicate/default policy errors, and a Rust-registered custom transformation. Independent locked workspace regressions and broader mandated checks are pending.

## Safety scope inventory

No unsafe block, unsafe function, or unsafe impl is added or modified by this change. Both public entry points call the existing ordinary source compilation machinery (`load_sources_internal`); parsing and compile-time transformation-name resolution are inherited paths. The composed preprocessing itself only scans Rust strings and constructs source text/vectors. The common loader can compile rules using existing subsystems, including detector FFI when a rule selects such an operator; this is inherited, not introduced or changed here. A current-head §6.4 review must confirm affected objects against final rule support and call graph; no safety conclusion is claimed by this record.
