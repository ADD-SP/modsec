# T2794-APPENDED-ARGUMENT-SEMANTICS-001

- Category: semantic differences / missing selector preparation.
- Status: repaired in author-tested bounded scope; independent verification pending, OPEN.
- Observed SHA: `18c88b7a2ca25d455ef21c3a206d0034df72f23b` (#1314 included).
- Dependency: #1336 `b04920f270f3f729ad993e3a9cf5c8c163da42da`, preserved.
- Repair SHA: `5cf826b22107fda98f9e21ec43ff78c44e3c20e3`; task T-2794.
- Scope: ordinary positive standalone ARGS/GET/POST value selector updates,
  physical literal spelling/traversal, caseless combined/form regex selection,
  bare/pattern appended overlap and per-success TX effect multiplicity.
- Minimal originals and both results: `verification/appended-args-semantics/minimal/`.
  With `/?BaSkEt=one`, native literal identity ARGS:BaSkEt vs baseline
  ARGS:basket; native regex match vs baseline miss; native bare+append TX.count=2
  vs baseline 1. Fixed results agree. All raw source/configuration and reproduction
  commands are in the bilingual evidence README and provenance file.
- Root causes: identity gates omitted updated literals; missing ARGS/POST regex
  caseless flag; ByMsg bare/literal originals lacked compiled IR; first-selector
  ownership erased appended overlaps; effects needed independent per-selector order.
- Permanent regression: target_update::combined_args_append::
  appended_argument_values_preserve_spelling_traversal_and_multiplicity (468
  paired fixtures) and target_list unit guard for explicit union/append/exclusion/
  inline-case override. Existing tests and #1336 scope retained.
- Full 48-file baseline: 30 differing files. After: 12 exploratory count-admission
  files differ; scoped 36 files/468 pairs agree. Not random/independent evidence.
- Related separate gap: T2794-REGEX-COUNT-ADMISSION-001.
- HELD: inaccessible seven isolated fresh counterexample linkage, exact-input
  ingestion/revalidation; independent original+variant validation;
  Safety; byte references/audit/persistence outside observation scope. Do not close
  based only on these author measurements.

## Published T-2787 residual follow-up

The separately published artifact `adfb0919-4a65-4009-86e8-abdc29576433` was
received after the original evidence. Author replay on e6c6132b independently
confirmed: reduced value overlap and ById physical spelling already agree;
ByMsg literal order still differed. Legacy whole-rule original-pattern scheduling
was overwriting selector-local appended literal traversal. Generic scheduling
precedence is corrected at `80c4e043b191833d491b36569ef40bcb5519b34d` and guarded
by `target_update::combined_args_append::
appended_literal_traversal_is_not_overwritten_by_original_pattern_grouping`.
After: all eight value/identity reductions and three new author distinguishing
variants agree. Three positive name multiMatch reductions remain different,
registered separately in T2794-NAME-MULTIMATCH-001; negative agrees. Evidence:
`verification/appended-args-semantics/t2787-followup/{before,after}/` and replay
commands. This updates only the new public cases; seven prior isolated-case
linkage and independent fix verification remain HELD. Verifier conclusions are
not overwritten or treated as author evidence.

Final source checks at 80c4e043: clean locked build, target_update 133, workspace
(including §2.1/library 328), nightly fmt and affected all-target Clippy passed
in job-0000000000004823. See bilingual evidence README for commands/artifacts.
Independent/Safety validation remains pending; this Gap is not closed.
