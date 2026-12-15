# Prepared unit outcome projection

`project_outcomes.py` is a reporting-only join; it does not execute an engine or
the native reference. It joins discovery case positions to prepared JSONL
operator/transformation records by category, relative source path, and
zero-based ordinal. Original source and outcome objects remain embedded
separately. Missing positions and unmatched side rows are retained; multiple
side rows at a position are marked duplicate. Unresolved discovery records
remain in the ledger and are not manufactured into cases.

An operator row is marked `comparable` only with an exact source digest, typed
boolean expected and observed verdicts (booleans are not integers), no adapter
error, coherent assertion, and equal explicit conversion/effective-input
evidence. Capture bytes are not interpreted as verdicts. Stale/missing digest,
missing/conflicting conversion evidence, transformations, malformed rows,
and unavailable outcomes cannot pass. When an outcome lacks a digest, an
explicit `--bindings` mapping from its nonempty row `id` to the exact relative
source path is required; it does not establish an ordinal, category, verdict,
or conversion evidence. No identity is inferred from a display name.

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
conflicting/missing conversion evidence. This projection is not a rewrite of
VERIF-REF-REGRESSION-001 and claims no broader replay coverage.
