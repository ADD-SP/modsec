# Rust unit fixture replay (incremental)

This test-only workspace binary directly invokes implemented public byte and
numeric operator APIs (`modsec::operators`) using hexadecimal byte fields on
stdin. `replay.py` streams/batches every operator row in the tracked v3.0.17
inventory through it and writes aligned JSONL observations to
`results/operators.jsonl`. IDs are the inventory's category/source/ordinal;
the input, parameter, original return expectation, observation, assertion and
adapter error are retained per row. Unsupported operators and malformed data
are explicit rows, never omissions or passes. This does not claim parity for
rows without observations or that the original C++ tests were executed.

Reproduce batch execution and then stream execution:

```sh
python3 verification/unit-replay/replay.py --mode batch \
  --output verification/unit-replay/results/operators.jsonl
python3 verification/unit-replay/replay.py --mode stream \
  --output /tmp/operators-stream.jsonl
```

Input rows are `operator<TAB>input-hex<TAB>parameter-hex`; output is either
`observed<TAB>0|1`, or a categorized adapter error. Expected values are never
sent to Rust. The inventory remains untouched in `../unit-inventory`.
