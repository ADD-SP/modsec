# West batch observation comparator

`verification/west/comparator.py` is a standard-library-only, offline comparator for adapters that capture observations from two local implementations. It does not load rules, invoke either engine, create traffic, or claim reference correctness. Use only benign synthetic fixtures unless operating under an approved local test harness.

## Input contract (schema version 1)

Input is one UTF-8 JSON object (or JSON Lines with `--jsonl`):

```json
{
  "schema_version": 1,
  "case_id": "fixture-001",
  "reference": {
    "load": {"accepted": false, "rejection_reasons": [{"category": "syntax"}]},
    "transactions": []
  },
  "candidate": {
    "load": {"accepted": false, "rejection_reasons": [{"category": "syntax"}]},
    "transactions": []
  }
}
```

Each side must contain `load.accepted` (boolean), `transactions` (ordered array; use `[]` to explicitly report none). A rejected load must include a non-empty `rejection_reasons` array of objects, each with a non-empty stable semantic `category` or `code` rather than engine-specific prose. Empty or malformed reason evidence is inconclusive, not compatible. Every transaction has a non-empty, side-unique `transaction_id`, a `coverage` array listing each required class exactly once, and an `observations` object containing each of those classes. The required class names are `lifecycle`, `rules`, `variables`, `effects`, `intervention`, `logs`, and `persistent_state`. Use empty values to explicitly report that a class had no events/values; do not omit a class. The `coverage` declaration is an adapter assertion, not proof of truthful capture, and independent adapter review remains necessary. Keep transaction order and effect arrays in execution order. Omit nothing merely because outcomes seem equal. The schema version must be an integer (not JSON `true`).

The tool compares provided values exactly, recursively; array order matters. It does not normalize time, random IDs, or addresses. An adapter that needs normalization must retain original records and perform documented, semantics-preserving normalization before invoking this tool; never merge transaction identities or erase time intervals/order. The report always embeds the unmodified input under `raw`. Status is `compatible`, `different`, or `inconclusive`; absent or malformed required data is inconclusive, never a pass. `different` paths identify the differing observation. JSON parsing errors are surfaced as CLI errors.

## Run

```sh
python3 verification/west/comparator.py paired.json
python3 verification/west/comparator.py --jsonl batches.jsonl -o report.jsonl
python3 -m unittest discover -s verification/west -v
```

This is a standalone first comparator, not an independently reviewed/approved formal verification tool. It does not generate rules, shrink counterexamples, invoke ModSecurity, or satisfy §§5.5–5.7 randomized validation requirements. Adapters, normalization policy, full capture coverage, cross-transaction state lifecycle, and independent tool review remain future work.
