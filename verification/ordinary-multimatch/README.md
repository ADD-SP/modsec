# Case-insensitive multiMatch actions

`multiMatch`, `multimatch` and other ASCII case variants use the same ordinary
rule action. For REQUEST_HEADERS values, the original value and each changed
adjacent transformation result are tested; an unchanged result is not another
round. Equal-valued physical headers remain independent. For example:

```apache
SecRule REQUEST_HEADERS:X-Fruit "@contains ear" "id:281302,phase:1,pass,multimatch,t:none,t:lowercase,t:removeWhitespace,setvar:tx.rounds=+1"
```

A `Pear` header increments twice, not three times. Start the TX counter explicitly
if its initial value matters. Invalid multiMatch arguments are rejected. Existing
unsupported target combinations still reject. No new public Rust API.

Header-rule message multiplicity remains different from native; name collections,
other target-family round semantics and complete logging compatibility are not
claimed. See [the evidence report](REPORT.md) and open Gap records.
