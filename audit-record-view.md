# Finalized audit record view

`Transaction::finalized_audit_record()` provides an opt-in, typed in-memory view after logging has finalized an eligible audit decision. It exposes the currently supported selected sections in canonical order and borrows transaction facts. It is not a serialized ModSecurity record, does not claim raw serial formatting, and does not write files or alter routing/sinks. Unimplemented sections and unavailable facts are not synthesized. The initial view includes section selection and request/response processing eligibility flags; rule messages retain the existing `RuleMessage`/`RuleMessageContext` metadata.

