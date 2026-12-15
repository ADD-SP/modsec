# Retained message attribution

`Transaction::message_contexts()` is a read-only slice aligned by index with
`Transaction::messages()`. A context carries the process-local observer
transaction token, phase, effective decision, optional status, and declaration
origin when known. Keep the message and its context at the same index; do not
join records across transactions using rule ID, since repeated rule occurrences
are distinct. Contexts are retained after evaluation, including when a later
phase returns an error. This does not change log delivery or observer callbacks
and makes no claim of native ModSecurity parity.

The context describes the rule responsible for the completed message, including
the chain owner rather than a child template. A missing origin means the
declaration source is unavailable, not that the rule was unsourced. Existing
`RuleMessage` struct literals remain unchanged.

See the `Retained message attribution` Rustdoc example and
`docs/retained-message-attribution.zh-CN.md`.
