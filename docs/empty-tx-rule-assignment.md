# Empty TX member in a rule assignment

An ordinary literal empty TX member in a rule action (for example,
`setvar:TX.=apple`) is accepted as a rule-level no-op: evaluation continues, but
the action does not create an empty-name TX entry or assign `apple` to another
member. This behavior is deliberately separate from host state access. The
public Rust transaction-state API continues to reject empty names with its
typed `InvalidName` error.

This compatibility note is limited to the literal assignment measured against
ModSecurity v3.0.17. It does not specify dynamically expanded names, other
collections, or other assignment forms. See
[`verification/gaps/T-1698-empty-tx-member/README.md`](../verification/gaps/T-1698-empty-tx-member/README.md)
for the evidence, fixtures, and limits.
