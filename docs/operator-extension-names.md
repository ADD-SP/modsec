# Operator extension names

`OperatorRegistry` is a Rust-engine extension API; this does not imply that libmodsecurity exposes operator registration. Register custom names without `@`. Registration, duplicate detection, lookup, and rule compilation use ASCII-case-insensitive names. Names resolving to built-ins are rejected with the typed `OperatorRegistrationError::Builtin`; this includes `streq`, `containsWord`, and `strmatch` in every case. A near-neighbor such as `fruitLabel` remains an extension and can be called with `@FRUITLABEL`.

The regression `operator_name_contract` checks reservation, ordinary stock operators (`@streq`, `@containsWord`, and mixed-case `@StRmAtCh`), registered provider invocation across repeated matching/nonmatching transactions, and case-insensitive duplicates and lookup.
