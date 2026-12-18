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

All four filtered public-API integration test invocations passed (2, 1, 2, and 3 tests). They establish regression presence/pass only, not independent native parity. This initial attempt did not rerun originals/reduced fixtures against both native and Rust implementations. A later bounded independent rerun, separately recorded below, did execute four records and must not be conflated with this initial attempt. It also did not establish `/usr/local` runtime provenance, paired configuration equivalence, every evidence archive's SHA linkage, or complete variant coverage. Accordingly **all six conclusions remain pending/unverified**.

## Record conclusions

| Record | Evidence and conclusion |
|---|---|
| `T2483-001` | Regression `message_logging::plural_selector_identity` passed (2 tests); author evidence SHA linkage was not independently established, nor original/reduced and variants paired. Pending. |
| `T2906-ARGS-UNCHANGED-MM-001` | Regression `request_fields::value_transformation_rounds` passed (2 tests). Newer-main evidence records T-3002's related cross-check, explicitly says it did not rerun original ARGS fixture against native and does not close this gap. Original fixture/variants not independently paired here. Pending. |
| `T2524-SINGULAR-001` | Regression `message_logging::singular_continuation_identity` passed (1 test); paired original/reduced/variants and author-evidence exact-SHA confirmation not done. Pending. |
| `T2531-001` | Open/partial. A later bounded independent paired rerun at `0ec7f9af1d48a58b2a49f944d3f648c71648039a` reported 334/334 sampled cases agreeing (native accepted 197); this does not exhaust the 46-case historical residual matrix or prove author archive SHA linkage. Pending/open; no broad scanner claim. |
| `T-2474-001` | Regression `default_action_groups::implicit_transform_action` passed (3 tests). A later bounded independent paired rerun at `0ec7f9af1d48a58b2a49f944d3f648c71648039a` reported original rejection on unsupported whole-TX collection and listed simple variants passing; partial scope only. Pending/partial. |
| `UNIT-SELECTION-IDENTITY-001` | Verification fault, with unresolved selection identity and restricted/indeterminate rows unexecuted. Regression pass cannot establish suite completion; pending/open. |

## Erratum and interpretation

**Correction to the prior report and PR description:** a four-record bounded paired rerun was in fact documented in `verification/gaps/batch-3-independent-rerun.md`, committed at `0ec7f9af1d48a58b2a49f944d3f648c71648039a`. Independent reviewer `agent-7329` then reran those four harnesses against the exact published `0ec7f9af1d48a58b2a49f944d3f648c71648039a` head; review evidence is PR comment `6412153600`. Outcomes: T2906 151/156 equal (five differences); T2531 334/334 agree; T-2474 is partial because original whole-TX collection is unsupported; UNIT selection 13/13 actual agreement but only 2/13 original assertions pass and 4323 receipts are absent. These bounded executions were not six complete reruns and do not establish provenance of all author archives, exercise T2483/T2524, eliminate residuals, or close/verify any gap. The four filtered Rust test commands recorded above were the distinct initial check at `30bf3e78367ba9b5a9654e8ac43ad2a098e70134`. The published PR body could not be edited through available tools; this committed erratum supersedes its stale claims. Future review should treat this report and the bounded rerun as authoritative provenance, and keep all six records open/pending.
