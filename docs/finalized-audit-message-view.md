# Finalized audit message view

`Transaction::finalized_audit_messages()` provides a synchronous borrowed projection after eligible logging finalization. It exposes the selected-H state and parallel per-occurrence message, phase, original expanded text, tag, and logdata slices. It does not serialize native H, change audit routing, or modify existing message/display readbacks.

`None` from the accessor means no eligible finalized record is available. Within the view, `selected == false` and absent slices mean H was not selected; selected H with no occurrences uses present empty slices. Each optional byte value distinguishes unavailable data (`None`) from available empty bytes (`Some(&[])`). Occurrence order and repeated tags are retained. All references borrow transaction-owned retained evidence.
