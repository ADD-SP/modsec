# RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001

- **Category/status:** unresolved retained-metadata formatting difference in a constructed count control; separate from numeric named-count difference `RESPONSE-HEADER-NAME-COUNT-PATTERN-001` and logdata association `RESPONSE-HEADER-REGEX-LOGDATA-001`.
- **Input/rule:** reconstructed ordinary rule targets `&RESPONSE_HEADERS_NAMES:/^X-Basket$/` and retains `%{MATCHED_VAR_NAME}`; synthetic single/duplicate/missing response-header cases are in the T-1923 paired evidence bundle.
- **Observation:** native formats the matched name as `RESPONSE_HEADERS_NAMES:regex(^X-Basket$)`; Rust reports `RESPONSE_HEADERS_NAMES:/^X-Basket$/`. In the 66-snapshot reconstructed `counts` matrix, complete outputs differed in all 66 when this observation was included; baseline and candidate Rust observations are identical. Numeric count semantics are tracked separately.
- **Evidence:** `verification/gaps/evidence/T1923/paired.tar.gz`, SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`; contains exact constructed rule fixtures, raw results, source and commands. These are reconstructed controls, not the unavailable complete original count fixture.

No production behavior was changed and no root cause or compatibility closure is claimed. The test matrix is finite, local, and uses ordinary synthetic labels only.

## Integrated-main follow-up

The current-main source-rebuilt paired matrix (`verification/gaps/evidence/T1923/current-main/`) confirms the constructed name-bearing count records still differ in 66/66 complete snapshots due to native regex canonical spelling versus Rust slash-pattern spelling, including the corresponding TX name field. Numeric count values agree in the separate values-only control. This record remains a distinct, unresolved formatting observation; the exact original private fixture is unavailable, and the participating matrix is not independent closure.
