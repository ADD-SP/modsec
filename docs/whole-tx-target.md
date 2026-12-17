# Whole transaction collection targets

An ordinary `SecRule TX` selects each currently assigned transaction-local
value, not the spelling "TX". Operators and transformations run on each value;
a successful candidate exposes `TX:key` through matched-variable context.
A missing/empty collection has no candidate, including for negated operators.
Actions can assign labels that subsequent rules and public `tx_get` /
`readback(b"TX")` calls observe. Transactions remain independent.

For example:

```apache
SecRuleEngine On
SecAction "id:248030,phase:1,pass,nolog,setvar:TX.apple=pear,setvar:TX.plum=guava"
SecRule TX "@streq pear" "id:248031,phase:1,pass,log,msg:'pear label',setvar:TX.later=melon"
SecRule TX:later "@streq melon" "id:248032,phase:1,pass,log,msg:'later label'"
```

This increment covers a standalone whole TX value target. Existing keyed,
regex-selected TX and host whole-TX readback remain unchanged. It does not
implement whole-TX unions, exclusions, count targets, implicit-phase admission
or omitted-action syntax. Multiple matching values, capture ordering and
all operators are not exhaustively compared here. No new public Rust API,
dependency or unsafe code is introduced. Evidence and commands:
[`verification/whole-tx`](../verification/whole-tx/README.md).

For standalone whole-TX rules with several matching values, retained `logdata`
uses the final successful candidate context. Actions still replay successful
values; a later keyed TX read observes their effects. See T2492-001 and the
ordinary distinct/repeated/empty fruit fixtures in `verification/whole-tx-logdata`.
