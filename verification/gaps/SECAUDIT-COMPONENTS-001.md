# SECAUDIT-COMPONENTS-001: Selected audit component metadata

- Category/status: bounded feature / implemented, author self-test pending independent review.
- Scope: section H of the finalized typed in-memory audit projection exposes effective configured `SecComponentSignature` values.
- Semantics: follows native v3.0.17 producer.components: source order, duplicates retained; no generated producer/version claims. H unselected omits the value (`None`); selected H with no declarations exposes an empty list. The API does not serialize a full audit record.
- Regression: `crates/modsec/tests/component_signature.rs::selected_audit_h_exposes_ordered_components_without_inventing_values`, covering ordering, duplicates, absent declaration, selected/unselected H, finalization and two isolated transactions.
- Limits: does not implement native serialization, producer identity/connector metadata, filesystem/routing behavior, or other audit policy changes.
- Evidence: compare local unmodified `/opt/modsecurity-3.0.17/src/transaction.cc` producer construction around `m_components` iteration (H section); test command/result recorded in PR.
