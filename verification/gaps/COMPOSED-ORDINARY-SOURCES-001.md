# COMPOSED-ORDINARY-SOURCES-001 — ordered defaults in ordinary source units

- Category: functionality / native semantic compatibility
- Status: implemented; follow-up regression for rejected unsupported metadata
- Scope: opt-in `Engine::load_sources_composed` and configured variant; in-memory labeled units, phase-one `pass,log` defaults with lowercase/uppercase/trim/hexEncode, and ordinary phase-one rules. Includes and other repeated-load settings are explicitly out of scope.
- Discovery SHA: `354922f8b8b6224642ef30e0e1cdb72a062b910b`
- Fix SHA: `63599950434a1a1ad447012ee84aa3c3c4006040` (metadata-loss fix; see follow-up finding below)
- Pre-change behavior: ordinary `load_sources` combined the units and rejected duplicate default actions. The existing constrained method-unit composition route was separate.

## Evidence and tests

Native v3.0.17 repeated-load evidence is preserved in Designer artifact `bee5d23a-21ac-4284-b4fd-9428589427ec` (SHA-256 `7898dacb0db2cc6e9705a0816f4f4337a89facb89226c320a7e989ee0fe4ae15f`). Reported fixture observations: ordered uppercase/lowercase and reverse chains, repeated hex encoding, inheritance when a later unit omits a default, no clearing from explicit later pass/log, rule-local `t:none` reset, and duplicate rejection in joined/include controls. Artifact contains benign synthetic fruit inputs, client, raw outputs, and reproduction scripts; it is not Rust verification and does not establish blanket native load equivalence.

Rust regression command: `cargo test -p modsec --locked --test composed_sources`. The target exercises header and TX consumers, order-sensitive defaults, repeated encoding, local reset, fresh transactions, source attribution, empty units, duplicate/default policy errors, and a Rust-registered custom transformation. Independent locked workspace regressions and broader mandated checks are pending.

### Follow-up finding: default metadata must not be silently lost

- Discovery: independent actual-combination trial comment #7776185382 at `7cf513779aa0f69e68bce2c905dc38de915cdd48` plus PR head `b48064337383085deba7f9c6d981fcb89966dd1b`.
- Raw input: `SecRuleEngine On`; rule 61001 explicitly labels itself `apple`; `SecDefaultAction "phase:1,pass,log,msg:'pear'"`; following rule 61002 inherits the default label.
- Observed before fix: plain combined loaders retained `(61001, Some("apple")), (61002, Some("pear"))`; both composed APIs accepted the source but returned `(61002, None)`. Root cause: `defaults::lower` discarded the `Metadata` returned by `lower_with_metadata`, and the composition policy checked only `DefaultAction` before reconstructing a declaration.
- Fix: composed API now uses `lower_with_metadata` and returns a typed `Unsupported` error at the declaring unit/path and physical line if message, logdata, tags, severity, setvar metadata or non-default status would be discarded. Ordinary `load` and `load_sources` remain unchanged and retain the labels.
- Regression: `composed_routes_reject_default_metadata_instead_of_dropping_it` tests both composed entry points, source attribution and typed error, plus ordinary loader controls. Raw external evidence artifact remains `a9e9f975-ef66-4112-b90d-9274c540eb38`; it contains the unmodified before-fix observation. Rust targeted result after fix: six tests pass; broader checks pending.

## Safety scope inventory

No unsafe block, unsafe function, or unsafe impl is added or modified by this change. Both public entry points call the existing ordinary source compilation machinery (`load_sources_internal`); parsing and compile-time transformation-name resolution are inherited paths. The composed preprocessing itself only scans Rust strings and constructs source text/vectors. The common loader can compile rules using existing subsystems, including detector FFI when a rule selects such an operator; this is inherited, not introduced or changed here. A current-head §6.4 review must confirm affected objects against final rule support and call graph; no safety conclusion is claimed by this record.
