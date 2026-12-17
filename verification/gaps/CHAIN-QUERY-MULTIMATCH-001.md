# CHAIN-QUERY-MULTIMATCH-001 — query-chain multiMatch effects

Status: **partially addressed; interior-member propagation remains open**.

The ordinary positive named-query chain starter path is addressed by PR #1056. On finite synthetic fruit-label inputs, a multiMatch starter with `t:none,t:lowercase` preserves each successful transformed candidate's observable parent rule message, TX counter, capture and RHS state before evaluating the later gate. The late gate may pass or fail; subsequent child, body, logging and control observations remain recorded. No recursive replay is used.

The distinct interior-query-member behavior is **not fixed or claimed as passing**. Paired observations show native v3.0.17 emits the outer starter ID with blank text for the interior propagation; it does not emit the interior member ID. Preserve the interior witnesses and counterexamples below for a separate follow-up. This is a functional compatibility gap, not a security finding.

## Evidence

`evidence/` retains the designer's exact-checkpoint paired AFTER bundle, its prior measured BEFORE records, reconstructed public #7793501680 fixture (original rule inputs were unavailable), same physical fixtures and transactions for both clients, raw native/Rust ordered observations, build/version records, comparison output, and source clients/scripts. The bundle's `REPORT.md` states endpoints, limitations and commands. It explicitly distinguishes current AFTER 2fd83b883ecd6a90b9d0fe66d3c3461f61f41b3c from historical BEFORE 713dbad0855feb7da2ac977645851fe366d9b4f7. Designer evidence is implementation-team evidence, not independent review.

The paired report measures starter configurations at 38/90 agreeing rows BEFORE and 90/90 AFTER; total 81/198 BEFORE and 133/198 AFTER, with no previously agreeing rows regressed. Interior remains 65/108 differing rows. Counts are ordered-message observations in the stated synthetic matrix, not a broad compatibility claim.

## Reproduction and limits

From a checkout containing both endpoints, run `bash evidence/reproduce.sh <repo> <output-dir>`; AFTER-only is `bash evidence/measure-after.sh <repo> <output-dir>`. Scripts compile source clients and use installed unmodified ModSecurity v3.0.17. Review script/environment prerequisites in `evidence/REPORT.md`; all samples are local and synthetic. Do not infer original unpublished rules: the fixture reconstruction and that limitation are explicit in the report.
