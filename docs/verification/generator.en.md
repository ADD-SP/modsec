# Oracle-beta rule generator

`tools/oracle_beta/generator.py` is a dependency-free, seeded JSONL generator for a small documented subset of SecLang. It emits a `SecRule`, its synthetic local transaction, and feature labels. It never sends traffic. Run:

```sh
python3 tools/oracle_beta/generator.py --seed 42 --count 100 --format jsonl
python3 tools/oracle_beta/generator.py --seed 42 --count 10 --format rules
python3 -m unittest discover -s tests/oracle_beta
```

The current subset combines finite request-target/operator/transformation choices with phase 1 `pass,nolog` actions. Each target is selected together with a matching synthetic transaction value, and the comparison operand is that value after the selected transformation. Collection fixtures retain collection shape: `ARGS` is an object keyed by argument name, `ARGS_NAMES` is a list of names, and `REQUEST_HEADERS` is an object keyed by header name. This makes the pair's fixture intent explicit, but does not establish official parser acceptance or execution semantics. It is not a complete transcription of the v3.0.17 grammar and generated rules are not certified valid by this generator; the official implementation remains the oracle. Generation is reproducible for a given Python runtime, seed, and version. The ordinal-derived IDs are run-local.

## Integration needs

The batch harness should consume JSONL records, pass rule text to isolated local reference and candidate adapters, pass the transaction object to transaction adapters, retain raw outputs, and count only successfully compared unique cases. Add a versioned grammar expansion, legal combination/mutation modes, reducer, normalized judgment schema, and evidence manifest before treating this as a §5.3–5.6 verification suite. Pin and report the Python runtime; this implementation adds no third-party dependencies.
