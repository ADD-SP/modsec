# Result reconciliation

`reconcile.py` joins JSONL declared inventory and two runner-shaped terminal projections by the exact tuple `(suite, revision, source, ordinal, hash)`. Each row requires those fields; terminal rows may additionally contain `content_hash` and `error`. The content hash is the compared output identity, not the inventory input hash.

Run with `python3 verification/crs_offline/reconcile.py --inventory inventory.jsonl --left left.jsonl --right right.jsonl --discovery partial`. Discovery is stated independently (`complete`, `partial`, or `unknown`); invalid values are reported. The summary keeps discovery scope, side terminal row/key counts, and usable comparisons separate. Issues distinguish invalid rows/scope, duplicate keys, orphan and missing keys, runner errors, revision mismatches, and output content mismatches. Counts never establish pairing. A usable comparison requires exactly one non-error result on each side for one declared identity. This report does not establish that discovery was exhaustive.

The self-test uses harmless synthetic identities only: `python3 -m unittest discover -s verification/crs_offline -p 'test_reconcile.py'`.
