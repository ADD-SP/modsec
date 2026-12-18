# Batch 3 independent verification (T-3020)

## Scope and reproducibility

This is an independent verification attempt against the unmodified checkout at
`30bf3e78367ba9b5a9654e8ac43ad2a098e70134` (the dispatch base/current main used
for this report). No production implementation or author evidence was changed.
Local-only inspection and testing; no external traffic or sensitive inputs.

Commands run:

```sh
git rev-parse HEAD
cargo test -p modsec --test message_logging plural_selector_identity --locked --offline
cargo test -p modsec --test message_logging singular_continuation_identity --locked --offline
cargo test -p modsec --test request_fields value_transformation_rounds --locked --offline
cargo test -p modsec --test default_action_groups implicit_transform_action --locked --offline
```

All four filtered Rust public-API integration test invocations passed (2, 1, 2,
and 3 tests respectively). They establish current-checkout regression presence
and pass status only. **They are not independent paired comparisons**: the
target tests encode author-provided expected results and were not treated as
proof of native parity. No original/reduced fixtures were independently run
against both the unmodified `/usr/local` ModSecurity 3.0.17 and Rust API in this
attempt. Thus no record is marked independently verified.

## Record conclusions

| Record | Current-main code/regression evidence | Independent native-vs-Rust rerun | Result/status |
|---|---|---|---|
| `T2483-001` | Regression `message_logging::plural_selector_identity` exists and passes (2 tests). Gap record points to `T-2483-plural-identity/`; no separate revalidation of author-evidence SHA provenance completed. | Not performed. | Pending; require paired original/reduced fixture and relevant variants on identical benign configuration/inputs, plus exact-SHA evidence provenance. |
| `T2906-ARGS-UNCHANGED-MM-001` | Regression `request_fields::value_transformation_rounds` exists and passes (2 tests). | Not performed. Author record itself lists independent current-head/main verification pending and preserved residuals. | Pending; pair fixture/variants with native 3.0.17 and inspect retained callbacks/state; establish evidence-to-SHA and scope residuals. |
| `T2524-SINGULAR-001` | Regression `message_logging::singular_continuation_identity` exists and passes (1 test). | Not performed. | Pending; paired run of fixture and variants and author evidence exact-SHA confirmation required. |
| `T2531-001` | The JSON explicitly says open/partial and lists 46 historical residual cases; only author-described bounded subset is rerun. | Not performed. | Pending/open; full affected residual matrix and relevant variants need paired rerun; no basis for closure or broad scanner claim. |
| `T-2474-001` | Regression `default_action_groups::implicit_transform_action` exists and passes (3 tests). Record says full original still rejects due unsupported whole-TX collection; partial fix only. | Not performed. | Pending/partial; whole original/reduced fixtures and relevant variants must be compared on both implementations; partial status must remain. |
| `UNIT-SELECTION-IDENTITY-001` | Record is a verification fault with unresolved historical selection identity, restricted/indeterminate rows unexecuted. | Not performed. | Pending/open; not a repaired semantic gap proven by these filtered regressions. Preserve unexecuted rows and evidence limitations; no suite-completion inference. |

## Limits

This attempt verifies selected permanent regression execution on the exact
checkout, not compatibility. In particular it does not establish `/usr/local`
library provenance/version by runtime inspection, native fixture output, paired
configuration equivalence, evidence SHA linkage for every author archive, or
complete variant coverage. Existing record status and author materials remain
untouched. All six remain unverified; the specific evidence gaps above must be
closed by a later independent paired run before status can change.
