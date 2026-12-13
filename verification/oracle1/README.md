# Oracle 1: grammar fixtures and batch differential harness

This tool is deliberately independent of the production Rust engine. It creates
synthetic local-only rule inputs and drives two explicitly supplied adapters;
it performs no network requests. This initial generator covers a useful subset
of the v3.0.17 directive shape (SecRule, SecAction, SecMarker, chaining,
operators, transformations, actions, and malformed mutations), not the entire
official grammar. Do not treat its output count as completed differential
verification until both adapters have returned reliable results.

## Adapter contract

An adapter is a local executable command. It reads one JSON object per stdin
line and emits one JSON object per input line. Input is the case object, with
`kind`, `rules`, and (for executable rules) `transactions`. The adapter should
report loading acceptance/rejection, structured load error category, and all
host-observable transaction results, variables, interventions, and logs. It
must use the same isolated configuration and initial state for each case.
Canonicalize only permitted nondeterminism, preserving event order and ID
relationships. The harness compares returned JSON values and retains raw values.

```sh
python3 verification/oracle1/generate.py --seed 491 --count 10000 > cases.jsonl
python3 verification/oracle1/differential.py \
  --reference ./local-reference-adapter --candidate ./local-engine-adapter \
  --input cases.jsonl --report results.jsonl
```

On a mismatch the harness greedily removes rule lines and transaction fields
while preserving the mismatch. `results.jsonl` includes original input, both
raw adapter values, and the minimized case. Save the seed, command lines,
adapter versions/build information, configuration, and report with each run.
The adapters and their isolated fixture setup are intentionally not provided by
this generator package.
