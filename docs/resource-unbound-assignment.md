# Ordinary unbound RESOURCE assignment

Measured ordinary rule-level `setvar:RESOURCE.member=value` assignments before `initcol:resource` complete without error but create no value. Reads remain empty later in that transaction, after binding, and in a fresh transaction. This is distinct from a missing member in a bound collection. Bound assignment behavior and host `ResourceCollection::bind` validation are unchanged. The paired source-built v3.0.17 observations and their reconstruction limitation are retained under `verification/T2119-resource-rhs/`.

Scope is limited to ordinary assignments; dynamic selectors, delete/expiry, and host-created empty bindings are not claimed. `crates/modsec/tests/resource_binding_action.rs` preserves the unbound, later-bound, fresh-transaction, and malformed-input controls.
