# Selected audit producer components

When audit logging finalizes an eligible transaction and section H is selected, `FinalizedAuditRecord` exposes `AuditLogSection::producer_components`. It is an optional borrowed slice containing the effective `SecComponentSignature` values, preserving order and duplicates. The values are source metadata; this API does not invent a ModSecurity or connector version/identity.

When H is not selected, the field is `None`. An explicitly selected H with no declarations is an empty slice, not an inferred value. Like the other typed facts, it is in-memory only, available through the synchronous host callback, and does not serialize, write, route or automatically log anything. Existing audit policy and destination behavior are unchanged.

The native v3.0.17 implementation places configured components in producer.components in H. This projection covers the configured values and selection semantics only; it does not claim to implement the complete native JSON audit record or unsupported producer fields. See §5.5 gap records for this bounded scope and regression.
