# Bounded method-unit composition

`Engine::load_method_sources` synchronously compiles an ordered slice of N independently labeled configuration
units. `Engine::load_method_units` remains as a compatibility wrapper for the original two-unit API. The bounded subset accepts ordinary `REQUEST_METHOD` rules and an optional `SecRuleEngine On|Off|DetectionOnly` setting in any unit. The first explicit mode wins; when it is omitted the first later explicit
mode or the usual DetectionOnly default applies. Rules compile once from the
units in caller order in one normal compiler pass; diagnostics retain each source label (including repeated labels). Unsupported directives,
other rule targets, and chained/split syntax return typed `SourceError`
failures. Nothing is silently dropped. This API does not combine `RuleSet`
stores. Existing `load_sources` keeps its single combined-stream semantics.

The public regression `method_units` checks three-unit order with a middle nonmatch, reordering, repeated labels, duplicate IDs, unit continuation boundaries, failed-candidate atomicity with a live transaction, and unsupported composition. It also measures a deliberate difference: On in
unit one and Off in unit two allows the fruit-method deny to intervene under
`load_method_units`; concatenated `load_sources` uses the latter Off setting
and continues. Evidence from the participating native v3.0.17 investigation is
archived as artifact `992bb4b3-7bca-47b1-9822-491824626697`; it measured split
On→Off blocking versus combined On→Off non-blocking with benign synthetic
methods. It is design evidence, not independent verification of this Rust API.

Run `cargo test -p modsec --locked --test method_units`. The native evidence in `verification/method-units/README.md` uses benign fruit method labels and separate sequential public v3.0.17 loads. It is bounded evidence only: repeated native `RulesSet::load` behavior is not asserted to equal arbitrary multi-file configuration semantics, nor does it establish general syntax/parity.
