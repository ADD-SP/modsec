# VERIF-SESSION-SKIP-ROWS-001: retained regression stage-error rows

- **Category/status:** verification evidence; adapter disposition clarified
- **Source:** ModSecurity v3.0.17 regression fixture `action-skip.json`, source ordinals 0 and 2.
- **Record digests:** `72d986338d56e80908d4c50d39e6860fd75d52227b47dcdd890a9c22675be895` and `0d1bfa13b34e985406c575ffe30c4f86ab5c7eed1415bb6c215df5fff332743b` (in ordinal order).

For each row, the retained metadata identifies the expected skip-diagnostic assertion (rule ID 2 or 3, respectively) and `http_code`; each assertion disposition is `not_evaluated`. Both observation categories are `stage_execution_error`. This is not an adapter failure, fixture pass, or independently confirmed native behavior. No raw record fields or diagnostic payload are reproduced here. No corpus execution or rule-source interpretation was done for this update.

The known summary is 780 cases: 639 load rejections, 139 phase-1 observations, 2 stage errors; 778 replayed, 2 errors. The previous 134 acceptance + 5 rejection aggregate reconciles to the 139 phase-1 observations; the aggregates classify that group differently but totals agree. This is metadata-level reconciliation only, not a fresh replay.

**Evidence limit:** available metadata is from an earlier Rust adapter report; no native result is available here, and assertions remain unevaluated. This update does not establish fixture-semantic compatibility or resolve an engine issue. Raw source records and report handles are deliberately not reproduced or linked in this public evidence.
