# Lifecycle coverage view (synthetic-only)

`lifecycle_coverage.view` is a passive, versioned join over already-retained
rows. Producers must provide `identity.path`, the original file SHA-256,
`identity.ordinal` (the source array index), `identity.stage_ordinal`, and an
explicit `stage_name`. It does not derive transaction/stage order from an
ordinal, compare implementations, or produce a verdict. Plan, call and measured
observation channels are retained separately. Missing, orphan, duplicate and
malformed rows remain explicit. A zero return value is data, not an assertion
of success; omitted measurements are missing, never default passes.

The Rust stage bridge calls lifecycle APIs in `engine_stage.py`; its call rows
are interpreted under that producer schema only. Native public scheduling is
in `reference_runner.cpp`; actual phase return rows are emitted at call sites
and bound to the transaction ID. v3.0.17's public wrapper entry points are in
`/opt/modsecurity-3.0.17/src/transaction.cc` (`processRequestHeaders`,
`processRequestBody`, `processResponseHeaders`, `processResponseBody`,
`processLogging`). The runner call policy is conditional: request body requires
nonempty bytes and response calls require supplied response data. These public
API definitions do not establish an individual FTW case's calls; only runner
records do. Source array identity is always the producer's preserved ordinal,
not a case position guessed from a stage.

KAT: `python3 -m unittest discover -s verification/crs_offline -p 'test_lifecycle_coverage.py' -v`.
Fruit labels and constructed rows only; no suite/corpus input, runner execution,
comparison verdict, or compatibility claim. This narrow view does not yet
normalize every historical producer output schema; adapters must explicitly
map their retained rows without changing the source records.
