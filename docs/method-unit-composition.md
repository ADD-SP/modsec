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

Run `cargo test -p modsec --locked --test arguments method_units::`. Native evidence in `verification/method-units/README.md` uses benign fruit labels and separate sequential public v3.0.17 loads. Participating-designer repro bundle `2026c2b3-8518-4c98-b9f2-060ac4906dbb` and bilingual report `00b7ddb4-5f84-4a3d-9514-7dc386c9b0a0` record nine scenarios/36 transactions: ordered APPLE results 712401 then 712403 around nonmatching PEAR, reversed order, per-label matches, repeated-label behavior, duplicate-ID and continuation controls. Native successful prefixes remain after later rejection: repeated native loads are not atomic, and no transaction was live during load. Thus native results do not establish Rust atomic publication (covered by the Rust regression), arbitrary multi-file equivalence, or general syntax/parity.
