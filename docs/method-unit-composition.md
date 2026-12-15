# Bounded method-unit composition

`Engine::load_method_units` compiles a narrow pair of independent configuration
units: an optional first `SecRuleEngine On|Off|DetectionOnly` setting, then a
second unit containing optional engine mode and ordinary `REQUEST_METHOD`
rules. The first explicit mode wins; when it is omitted the second explicit
mode or the usual DetectionOnly default applies. Rules compile once from the
second unit and diagnostics retain its source label. Unsupported directives,
other rule targets, and chained/split syntax return typed `SourceError`
failures. Nothing is silently dropped. This API does not combine `RuleSet`
stores. Existing `load_sources` keeps its single combined-stream semantics.

The public regression `method_units` measures a deliberate difference: On in
unit one and Off in unit two allows the fruit-method deny to intervene under
`load_method_units`; concatenated `load_sources` uses the latter Off setting
and continues. Evidence from the participating native v3.0.17 investigation is
archived as artifact `992bb4b3-7bca-47b1-9822-491824626697`; it measured split
On→Off blocking versus combined On→Off non-blocking with benign synthetic
methods. It is design evidence, not independent verification of this Rust API.

Run `cargo test -p modsec --locked --test method_units`.
