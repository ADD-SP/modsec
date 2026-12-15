# EARLY-IMPLICIT-ACTION-001 — phase-1 implicit action before default

Scope: ordinary `SecRule`, explicit `phase:1`, no explicit disruptive action, with benign fruit-label metadata. No `SecAction`, phase inference, alias behavior, or broader action fallback claim.

## Finding and original public fixture

The reported fixture is preserved in the task's source observation `verification/gaps/T694-default-metadata-native.cpp`: rule 776 precedes `SecDefaultAction`, while later ordinary rules inherit its literal tags. The differentiating defect is that the earlier rule can omit `pass`/`log`; on fixed Rust base `7b0d785c1f8151a72c24a41069ea2d02fb02c578`, this phase-explicit ordinary rule fails load validation, whereas unmodified native 3.0.17 accepts it and logs the matching rule. The native source is preserved unchanged.

## Minimal native controls

`EARLY-IMPLICIT-ACTION-001-native.cpp` tests the same rule both with no default and with a later `SecDefaultAction "phase:1,pass,tag:'fruit:apple'"`. Rule: `SecRule REQUEST_METHOD "@streq GET" "id:7410,phase:1,msg:'early plum',tag:'fruit:pear'"`. It runs GET, POST, GET as separate transactions. Native reference is the installed, unmodified v3.0.17 public C++ API (`pkg-config --modversion modsecurity` = `3.0.17`).

Build/run: `g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/EARLY-IMPLICIT-ACTION-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/early-implicit-action && /tmp/early-implicit-action`.

Observed: both configurations load 1 rule with empty parser error; each GET has exactly one record for 7410, POST has zero, and fresh GET again has one. Without default tags are `[fruit:pear]`; with later default tags are `[fruit:apple][fruit:pear]`. The reference emits expected unset-server-callback warnings while retaining the public transaction records. No external traffic.

## Rust change and coverage

`compile.rs` now permits the implicit-action case only when an ordinary rule explicitly supplies its phase; missing phase remains subject to existing validation. No default is fabricated, and default inheritance, explicit disruptive actions and metadata parsing are unchanged. The permanent public-API regression `earlier_explicit_phase_ordinary_rule_uses_implicit_action_and_later_tags` asserts absent/present default behavior, match/nonmatch, effective tag order, and fresh-transaction isolation. Command: `cargo test --locked -p modsec --test default_action_crs earlier_explicit_phase_ordinary_rule_uses_implicit_action_and_later_tags` (passed 1/1).

The existing `crates/modsec/tests/phase1.rs` public-API §2.1 GET/POST/GET isolation regression remains required. Explicit pass/log controls and invalid/missing-phase validation remain in the existing action and load-validation suites; this report makes no claim beyond the fixture scope above.
