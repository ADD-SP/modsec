# VERIF-SESSION-SKIP-ROWS-001: retained SESSION.score stage-error rows

- **Category/status:** verification evidence; adapter disposition clarified
- **Affected artifact:** public issue #143 comment 7713667826, JSONL artifact `3b94786d-daf6-4f8d-ba9a-40afdadec442`, SHA-256 `245688e93e6bc597067c2a951ff4bbf7271a85b807ce4c0abe602bac14110c56`
- **Source:** ModSecurity v3.0.17 regression fixture `action-skip.json`, source-file SHA-256 `331749f8b500a0eb0433916891c78da3609a499e2182560af2e7d8e31812d64e`
- **Records:** source IDs `action-skip.json:0` and `action-skip.json:2`; UTF-8 byte ranges `[4,1271]` and `[2585,3852]`; exact source-record SHA-256 values `72d986338d56e80908d4c50d39e6860fd75d52227b47dcdd890a9c22675be895` and `0d1bfa13b34e985406c575ffe30c4f86ab5c7eed1415bb6c215df5fff332743b`

The source record bytes, decoded records, expectations and observations remain in the cited immutable JSONL, identified per row by source IDs and hashes above. The two expectations are skip diagnostic assertions for IDs 2 and 3 and `http_code: 200`. Both recorded observations are stage execution errors with diagnostic `request_headers:invalid TX variable name SESSION.score`; all assertions are `not_evaluated`. They are engine errors, not adapter failures, fixture passes, or independently confirmed native behavior. No corpus execution or rule-source interpretation was done for this update.

The JSONL summary is 780 cases: 639 load rejections, 139 phase-1 observations, 2 stage errors; 778 replayed, 2 errors. The previous 134 acceptance + 5 rejection aggregate reconciles to the 139 phase-1 observations; the aggregates classify that group differently but totals agree. This is metadata-level reconciliation only, not a fresh replay.

**Evidence limit:** the artifact is an earlier Rust adapter report; it does not include a native result for these records, and assertions remain unevaluated. This update does not establish fixture-semantic compatibility or resolve the underlying SESSION namespace engine issue. The original bytes are retained in the cited artifact rather than duplicated in this repository.
