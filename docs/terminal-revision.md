# Terminal revision spelling

The native v3.0.17 scanner includes the closing action-list double quote and
physical line endings in a final **unquoted** `rev:` value at file EOF. The Rust
loader preserves those bytes for `SecRule` and `SecAction`, including padding.

```apache
SecRule RULE:rev "@streq berry-r9" "id:293901,phase:1,pass,log,rev:berry-r9"
```

With final LF, that rule's candidate is `berry-r9"\n`, so it does not match.
Using `rev:'berry-r9'` or `rev:berry-r9,log` gives candidate `berry-r9` and matches.
Revision bytes are literal, not recursively expanded macros. This also affects
revision metadata returned in rule labels and retained messages.

This is a bounded physical-EOF compatibility repair, not a claim that all native
free-text scanning is implemented. Cross-declaration scanner consumption and
other metadata actions are outside its scope. Reproduction, known limitations,
paired native/Rust evidence and the open independent-verification record are in
[`TERMINAL-REVISION-001`](../verification/gaps/TERMINAL-REVISION-001.md).
