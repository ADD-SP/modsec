# GAP-REQUEST-COUNT-STREQ — request-header count string equality

- Category: compatibility support / behavior boundary
- Status: implemented; independent review and fixed-main comparison outstanding
- Scope: existing request-header count selectors only; no new target families; TX counts are measurement-only here and remain unchanged by this implementation.
- Found at: `f91366da5ceafe83e4f028c0ffa4ddb355f083b5`
- Expected: compare the decimal byte representation of the count with `@streq`; apply supported transformations through the normal rule evaluation path; preserve numeric operator behavior and dynamic operands.
- Actual: source behavior is covered by `crates/modsec/tests/request_count.rs`; native v3.0.17 fixture results and exact observations are retained in `verification/evidence/count-measure/`.
- Evidence: `verification/evidence/count-measure/README.md`; commands and original output are retained alongside fixtures.
- Root cause: count operands were restricted to numeric operators even though count values are represented as bytes during normal evaluation.
- Fix: permit byte equality for the existing supported request count selector while retaining numeric operators and normal transformations.
- Revalidation: pending independent review and mainline comparison; this PR's self-tests do not close the compatibility record.
