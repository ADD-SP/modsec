# Batch 3 independent verification (T-3020)

## Scope, integration and limits

The original independent checks were performed on `30bf3e78367ba9b5a9654e8ac43ad2a098e70134`, the dispatched baseline/current main then used; the evidence-only record update was committed as `0ec7f9af1d48a58b2a49f944d3f648c71648039a`. Current main advanced to `ff5ce293dbb1a918f463fe5f61112e5e5c0f0aa1` (T-3034 authorized checkout SHA), which is not an ancestor of this task branch. This PR integrates that exact main commit ancestry-preservingly. Integration brought later changes touching `T2906-ARGS-UNCHANGED-MM-001`; retained them, including the explicit independent cross-check limitation. Original verified checkout SHA and evidence are unchanged. None of the changed records is marked verified.

Local benign fixtures only; no external traffic or sensitive inputs. Prior author evidence is retained. Commands on the original checkout:

```sh
git rev-parse HEAD
cargo test -p modsec --test message_logging plural_selector_identity --locked --offline
cargo test -p modsec --test message_logging singular_continuation_identity --locked --offline
cargo test -p modsec --test request_fields value_transformation_rounds --locked --offline
cargo test -p modsec --test default_action_groups implicit_transform_action --locked --offline
```

All four filtered public-API integration test invocations passed (2, 1, 2, and 3 tests). They establish regression presence/pass only, not independent native parity. The assigned attempt did not rerun originals/reduced fixtures against both native and Rust implementations. It also did not establish `/usr/local` runtime provenance, paired configuration equivalence, every evidence archive's SHA linkage, or complete variant coverage. Accordingly **all six conclusions remain pending/unverified**.

## Record conclusions

| Record | Evidence and conclusion |
|---|---|
| `T2483-001` | Regression `message_logging::plural_selector_identity` passed (2 tests); author evidence SHA linkage was not independently established, nor original/reduced and variants paired. Pending. |
| `T2906-ARGS-UNCHANGED-MM-001` | Regression `request_fields::value_transformation_rounds` passed (2 tests). Newer-main evidence records T-3002's related cross-check, explicitly says it did not rerun original ARGS fixture against native and does not close this gap. Original fixture/variants not independently paired here. Pending. |
| `T2524-SINGULAR-001` | Regression `message_logging::singular_continuation_identity` passed (1 test); paired original/reduced/variants and author-evidence exact-SHA confirmation not done. Pending. |
| `T2531-001` | Open/partial. Historical residual matrix has 46 cases; no complete matrix or bounded paired rerun was performed in this attempt. Pending/open; no broad scanner claim. |
| `T-2474-001` | Regression `default_action_groups::implicit_transform_action` passed (3 tests). Existing evidence says full original still rejects on unsupported whole-TX collection; partial fix only. No paired original/reduced run here. Pending/partial. |
| `UNIT-SELECTION-IDENTITY-001` | Verification fault, with unresolved selection identity and restricted/indeterminate rows unexecuted. Regression pass cannot establish suite completion; pending/open. |

## Erratum and interpretation

Prior PR-body wording overstated the evidence as a verification result. As explained in PR comment `7843403140`, this was only a bounded regression cross-check, not the requested six paired independent reruns; it must not be construed as closing or independently verifying any record. This report preserves that correction in the repository because the available PR-reuse interface does not expose an update-body operation. The six gaps remain open/pending and require paired runs, exact-SHA provenance, and the record-specific variants and limits stated above.
