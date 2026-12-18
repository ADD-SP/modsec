# ARGS_GET Literal Physical Name Projection

- **ID:** ARGS-GET-LITERAL-PHYSICAL-NAME-001
- **Category/status:** semantic difference / fixed, awaiting independent re-verification
- **Scope:** supported standalone, positive phase-1 literal `ARGS_GET:<name>` evaluation; singular matched-name context, same-rule TX assignment, and logdata.
- **Found at:** integrated observation reported in public PR #1259 discussion comment #7825351796 (head `707b778681988d328b891dd787763d163541423d`).
- **Related:** T-2634 / PR #1269; public report of fresh ordinary v3.0.17 comparison, #1259 #7825351796.

## Reduced counterexample

```apache
SecRuleEngine On
SecRule ARGS_GET:fruit "@rx ^p" "id:263401,phase:1,pass,log,msg:'fruit',setvar:tx.name=%{MATCHED_VAR_NAME},logdata:'%{MATCHED_VAR}|%{MATCHED_VAR_NAME}|%{TX.name}'"
```

Ordinary transaction: `GET /garden?FrUiT=pear`.

| Observable | Unmodified v3.0.17 | Rust before fix |
|---|---|---|
| `%{MATCHED_VAR_NAME}` | `ARGS_GET:FrUiT` | `ARGS_GET:fruit` |
| `TX:name` assigned from matched-name macro | `ARGS_GET:FrUiT` | `ARGS_GET:fruit` |
| logdata | `pear|ARGS_GET:FrUiT|ARGS_GET:FrUiT` | `pear|ARGS_GET:fruit|ARGS_GET:fruit` |

The ordinary regex matched `pear` in both implementations; the discrepancy is the physical member spelling used for singular context and its projections. Public comparison: #7825351796. This record does not claim coverage beyond the scope above.

## Reproduction and repair

- Native v3.0.17 comparison and exact observations: public PR #1259 comment #7825351796, which records the ordinary client method, command, raw logs, and immutable evidence artifact `a86f16fd-4664-48d2-a8ed-85ba80592258`.
- Rust regression: `cargo test -p modsec --test ordinary_query_literal_context --locked literal_get_regex_keeps_physical_name_in_context_tx_and_log -- --exact`.
- Permanent regression asserts physical spelling in logdata and TX readback, then an ordinary nonmatching `apple` control asserts no message and no TX write.
- Repair: for the narrow supported standalone phase-1 positive literal ARGS_GET path, use the selected physical key in the singular context name. No ordering, count, pattern-selector, or bare-ARGS_GET behavior is changed.

The Rust regression was observed failing before repair (selector spelling in context and TX) and passing after repair. The native result cited above is the independent public observation, not a new run by this author.

## Omitted scopes

No claim is made for bare `ARGS_GET`, chains, `multiMatch`, negation, target updates, body collections, later phases, count/pattern selectors, or other variable families. These are outside this repair.
