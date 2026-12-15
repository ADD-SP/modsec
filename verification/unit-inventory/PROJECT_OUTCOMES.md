# Prepared unit outcome projection

`project_outcomes.py` is a reporting-only join; it does not execute an engine or
the native reference. It joins discovery case positions to prepared JSONL
operator/transformation records by category, relative source path, and
zero-based ordinal. Original source and outcome objects remain embedded
separately. Missing positions and unmatched side rows are retained; multiple
side rows at a position are marked duplicate. Unresolved discovery records
remain in the ledger and are not manufactured into cases.

An operator row is marked `comparable` only with the exact producer source digest,
producer ID (category/path/zero-based ordinal), typed verdicts, no adapter error,
coherent assertion, and conversions that recompute from the original fixture
input and parameter. The row retains raw and typed expectation, actual observation,
assertion, and conversion bytes. The paired projection separately reports the
fixture expectation and replay assertion; it does not discard measured differences
when both assertions fail. Stale/missing digest,
missing/conflicting conversion evidence, transformations, malformed rows,
and unavailable outcomes cannot pass. When an outcome lacks a digest, an
explicit `--bindings` mapping from its nonempty row `id` to the exact relative
source path is required; it does not establish an ordinal, category, verdict,
or conversion evidence. Operators deliberately do not accept path-only bindings.
Previously captured operator JSONL without the digest/conversion contract is
unreliable and must be regenerated; earlier operator comparisons based on those
rows are invalidated. Transformation comparison semantics remain unchanged.

Input discovery is the nested JSON ledger emitted by `extract.py`: file records
under `files` contain case records under `cases`, whose identity carries the
relative path, digest, and ordinal. The projection retains original file and case
records, including unresolved entries. Example:

```sh
python3 verification/unit-inventory/project_outcomes.py discovery.json \
  verification/unit-replay/results/operators.jsonl \
  verification/unit-replay/results/transformations.jsonl --output projection.json
python3 -m unittest discover -s verification/unit-inventory -p 'test_project_outcomes.py'
```

Synthetic fruit-label KATs use a temporary metadata tree passed through the real
`extract.py` function and cover nested ledger projection, unresolved file/case
records, reordered rows, duplicate labels, missing and
orphan positions, wrong verdict types, stale digest, absent binding, and
conflicting/missing conversion evidence, paired opposite observed verdicts that
both fail their assertions, wrong ordinal, and malformed typed expectation.
This projection is not a rewrite of
VERIF-REF-REGRESSION-001 and claims no broader replay coverage.

Transformation records are validated independently: row ID, category/path/ordinal,
source digest, converted input bytes and SHA-256, conversion marker, original
expected value, expected bytes, measured output bytes, actual-equality boolean,
assertion and adapter status must cohere. Both byte outputs remain available;
equality does not replace the fixture assertion. A reliably measured wrong
output is `comparable` with equality false and assertion failure, not a pass.
Empty bytes differ from missing fields. KATs cover same/different wrong outputs,
empty versus absent, stale hashes, changed identity, malformed expectation,
duplicates and a valid later sibling. Schema/conversion changes invalidate
transformation projections; input-conversion changes also invalidate its hashes
and prior transformation replays, but not operator verdicts. Checked-in legacy
transformation results predate this schema and must be regenerated before join.
