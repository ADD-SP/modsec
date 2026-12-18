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
  ingestion/revalidation; independent original+variant validation; final checks;
  Safety; byte references/audit/persistence outside observation scope. Do not close
  based only on these author measurements.
