# East observation comparator

This standard-library-only, offline tool compares paired records; it does not run either engine or adapt engine-specific output. Adapter authors must map observations into the versioned contract below without discarding source evidence. Input is UTF-8 JSON Lines, one independent case per line. Run `python3 tools/verification/east/compare.py observations.jsonl`; output is JSON Lines.

## Input contract (schema version 1)

Each case is an object with `schema_version: 1`, a stable `case_id`, and `sides.reference` and `sides.candidate`. Each side has `load` and an ordered `transactions` array. `load.accepted` is boolean. For rejected loads, both sides must also supply a normalized categorical `rejection_reason` and `load_effect` describing whether/how much configuration was applied; do not compare prose error strings. Each transaction has `transaction_id`, `observations`, and `effects`. `observations` is the adapter's structured set of host-visible lifecycle results, variables/collections, matches/captures, interventions and relevant log facts. `effects` is an ordered array of host-visible action effects. Preserve transaction order and persistent state across transactions in the observations. Use JSON scalar/object/array values and stable semantic identifiers; avoid engine-private details. Both sides must use the same rule/config/input identity, supplied by the surrounding case metadata if desired.

The comparator compares mapped values exactly and in array order. It does not infer equivalence, normalize timestamps, or waive volatile fields: adapters must retain raw records and provide consistently normalized semantic values in the mapped fields. Place unmapped engine-native evidence under optional case metadata, never replace it. Output includes the complete original parsed record in `raw` (invalid JSON lines are retained verbatim as `raw_line`). Missing or malformed required data yields `inconclusive`, never a pass. Transaction sequences must be arrays of objects; transaction IDs non-empty strings, observations objects, effects arrays. Rejection reason must be a non-empty string and load effect a non-null JSON value. Invalid required shape takes precedence over mismatches. Verdicts are `compatible`, `different`, or `inconclusive`; differences contain stable paths and reason codes. A `compatible` result is only compatibility of the observations actually supplied, not proof of engine compatibility.

## Test

Run `python3 -m unittest discover -s tools/verification/east -p 'test_*.py'`.
