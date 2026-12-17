# Identifier and phase action keyword spelling

The built-in `id` and `phase` action names in ordinary `SecRule` and `SecAction` action lists are recognized without ASCII case sensitivity. For example, `iD:93101,pHaSe:2` is treated like `id:93101,phase:2`. The argument is not rewritten: the identifier remains numeric and phase values retain their existing semantics. Other action names are not made case-insensitive by this rule; unsupported names still fail loading. Action order and custom action registration behavior are otherwise unchanged.

This compatibility increment is covered by `crates/modsec/tests/arguments/keyword_case.rs`. Native v3.0.17 differential confirmation, including all source-loading paths, remains pending; see `verification/gaps/ACTION-ID-PHASE-CASE-001.md`.
