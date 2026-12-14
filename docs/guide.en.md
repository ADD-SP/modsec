# Bootstrap engine guide

Run `cargo run --locked -p modsec --example minimal` to load the §1.3 SecLang sample once and process three independent borrowed request transactions (GET, POST, GET). The POST transaction reports the configured rule ID and status; the surrounding GET transactions are not affected.

The current generated LALRPOP lexer/parser deliberately accepts only `SecRuleEngine On` followed by zero or more single-line `REQUEST_METHOD` `@streq` rules with `phase:1,deny,status:N`. Uppercase alphabetic methods and numeric ID/status values are configurable. Other directives, variables, operators, actions, quoting/continuations, and syntax are outside this bootstrap and rejected. This is not full ModSecurity compatibility.

Run `cargo test --workspace --locked`; tests include the exact sample, configurable values, transaction independence and unsupported input/overflow cases.
