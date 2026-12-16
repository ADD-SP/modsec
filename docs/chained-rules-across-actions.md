# Chain association across independent actions

In the measured ModSecurity v3.0.17 behavior, a literal `SecAction` between an ordinary chained rule and its later nondisruptive child does not end the pending chain. The child remains a member of the starter's group. Execution evaluates the entire chain at the starter's position; independent `SecAction` rules then execute in their original relative order. A chain miss still permits those independent actions to execute. The Rust loader preserves this behavior without treating arbitrary intervening directives or disruptive child actions as valid continuations.

```apache
SecRule ARGS_GET:fruit "@streq pear" "id:7110,phase:1,pass,chain"
SecAction "id:7111,phase:1,pass,nolog"
SecRule ARGS_GET:child "@streq apple" "nolog"
```

The last rule has no ID and inherits the chain's phase/identity context; it is not a standalone rule. This bounded behavior is covered by `CHAIN-SECACTION-CHILD-001`; see that Gap and its evidence bundle for measured controls and limitations.
