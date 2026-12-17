# Ordinary unbound RESOURCE assignment

Measured ordinary `setvar:RESOURCE.member=value` assignments made before `initcol:resource` complete without error and do not create persistent or transaction-local RESOURCE values. Subsequent reads remain empty, including after a later binding and in fresh transactions. This differs from a missing member in an explicitly bound collection; bound writes continue to persist as before. Colon/dot RHS forms and literal/TX RHS assignments are covered by the retained paired evidence. Host binding validation remains unchanged.

Scope is limited to ordinary synthetic rule assignments; it does not establish behavior for dynamic selectors, deletion/expiry, or other collection families. See `crates/modsec/tests/resource_binding_action.rs` and `verification/T2119-resource-rhs/` for the evidence and reconstruction limitations.
