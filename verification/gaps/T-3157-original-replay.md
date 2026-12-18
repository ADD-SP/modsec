# T-3157 original paired replay: observed evidence and gaps

## Scope and provenance

This is a record of the original replay only, not a claim that the official regression suite completed or that compatibility was established. The run used repository SHA `fdc3d7bc132675392e712d5fd6480deb4237b016`; the source inventory had 780 authoritative occurrence IDs. The immutable raw run is artifact `c7222a53-a95b-48ec-abc4-7f7e7e74f755` (SHA-256 `a0a34a6a7a811bc76ec82dea275cc1133c8fcf1f3af09d0c6a05cf8833455a80`, 399186 bytes, gzip-compressed tar). Its `T3157-paired/results.jsonl` has exactly 780 rows; `manifest.json`, `isolation.json`, the captured source adapters, inputs, native executable, and per-case `effects/<occurrence>/{native,rust}.json` are retained in that same artifact. IDs are the `case_id` field, not inferred from filename.

## Tally (per occurrence ID)

An independent parse of every JSONL row found:

| Classification | Count | Meaning |
|---|---:|---|
| Incomplete / held | 780 | Every row has `assertion: held`; no occurrence can be counted as a completed assertion or matched case. |
| Matched | 0 | No row establishes an assertion-passing paired result. |
| Real observed differences | 0 established | No completed, reliable comparison is classified as an engine difference by this tally. This does not mean no differences exist. |
| Assertion outcomes (pass/fail) | 0 | No assertion outcome was completed. |

For clarity, `actual.status` is `not_run` for 764 rows and `paired_partial` for 16. The partial rows are not promoted to matched/different: incomplete side observations are not a completed comparison. The 780 held reasons and all actual result payloads remain individually inspectable in `results.jsonl`. This tally is occurrence-level, preserving duplicate source cases as distinct `case_id`s. Neither a completed native/Rust outcome difference nor a completed match was established; `real observed differences: 0 established` is not a finding that both engines agreed.

## Reproduction

The recorded execution was the tracked `verification/modsecurity-regression/paired.py --benign-incomplete` workflow (the run source snapshot is `T3157-paired/sources/verification/modsecurity-regression/paired.py`); the locked offline build succeeded, replay exited 1. The artifact was restored and its tar digest verified against the artifact SHA-256 above; all 780 `results.jsonl` rows were parsed. Reproduce the *analysis* without re-running the replay by extracting the raw artifact and parsing `results.jsonl`:

```sh
gzip -dc T3157-paired.tar.gz | tar -xf -
python3 - <<'PY'
import collections, json
rows = [json.loads(line) for line in open('T3157-paired/results.jsonl')]
assert len(rows) == 780
print(collections.Counter(row['assertion'] for row in rows))
print(collections.Counter(row['actual'].get('status') for row in rows))
PY
```

The original run's exact command line, environment, and side invocations are in `manifest.json` and `isolation.json`; do not interpret this analysis command as reproducing execution. No replay was repeated for this record.

## Evidence index

Every occurrence is indexed by `case_id` in the tracked companion [`T-3157-occurrence-index.jsonl`](T-3157-occurrence-index.jsonl) (780 entries; SHA-256 `febcae4fe03ab8d22855c422fbee42e1cdd1679b7601d0b3c5735e8e37aeabb3`). Each entry gives the authoritative source/ordinal, one-based `results.jsonl` line, `actual.status`, assertion, held reason, raw-record SHA-256, artifact-relative raw-record pointer, and classification. All entries resolve into `results.jsonl` in artifact `c7222a53-a95b-48ec-abc4-7f7e7e74f755`; that artifact's SHA-256 binds the original raw input and observations. The 16 partial rows additionally point to native/Rust effect snapshots under `effects/<case_id>/`; the corresponding artifact records remain the source of truth. Input files are under `inputs/`. `manifest.json` indexes executed commands and `isolation.json` contains captured execution/isolation details. No extracted archive is required in the repository.

The 16 `paired_partial` occurrence IDs are `action-setrsc.json#1`; `action-skip.json#1`, `action-skip.json#3`; `collection-resource.json#1`, `collection-resource.json#2`; `collection-tx-with-macro.json#2`; `issue-1831.json#3`; `variable-RULE.json#7`; and `variable-TIME.json#1`, `variable-TIME_DAY.json#1`, `variable-TIME_HOUR.json#1`, `variable-TIME_MIN.json#1`, `variable-TIME_MON.json#1`, `variable-TIME_SEC.json#1`, `variable-TIME_WDAY.json#1`, `variable-TIME_YEAR.json#1`. These are still incomplete, not pass/fail assertions or confirmed engine differences.

## Remaining work / concrete gaps

* Resolve why all cases are held and establish which side(s) ran for each occurrence; the 16 partial rows/effects are now enumerated and indexed, but their partial observations have not been adjudicated as complete behavior comparisons.
* Obtain a faithful, complete prelude/adapter path for occurrences currently held as external-resource or otherwise incomplete, in offline benign scope; do not weaken assertions or use external targets.
* Execute reliable paired observations for the incomplete IDs, compare all applicable observable outcomes, and separately tally matched, real differences, and assertion failures by authoritative `case_id`.
* Reconcile occurrence coverage with prior tracked evidence, including T-3081's `REG-CTL-*`, `REG-UPDATE-ACTION-*`, `REG-RUNTIME-STAGE-ERROR-001` and T-3024's `ARGS-COLLISION-ORDER-001`, plus T-2856's reported 16 additional pairs / 20 not rerun among 36 incomplete cases. Those references are leads, not evidence that this replay covered or resolved them. Prior claims remain limited to their original recorded scope.
* Enumerate and reconcile exact unexecuted occurrences with existing tracked manifests/results (including the named T-3081 and T-3024 records) and prioritize faithful offline prelude/adapter fixes. Finding those older records is not required to preserve their bounded claims here.
* Explicitly enumerate and prioritize unexecuted official cases and regression areas after reconciliation; add durable evidence and regression cases for every confirmed difference.

No gap is closed here. Closure remains subject to all §5.5 requirements: completed remediation where needed, independent successful re-verification, permanent regression coverage, and preserved case-level provenance. This record does not satisfy §5.5 closure or any suite-completion criterion.
