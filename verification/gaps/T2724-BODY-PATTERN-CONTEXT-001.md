# T2724-BODY-PATTERN-CONTEXT-001

- Category/status: semantic difference, T-2754 slice implemented; open pending
  independent exact-head verification. Not closed; remaining scope below.
- Observed revision: T-2724 query fix over bf61480a, integrated 4bff7b2d.
- Scope: ordinary positive phase-two form ARGS/ARGS_POST patterns with target
  append; combined ARGS noappend additionally fails selection.
- Evidence: verification/combined-args-append/after/*-2-*.form.* and inputs/
  configs; reproduce.sh sets FORM=1 on the public clients, sends POST /f,
  content type application/x-www-form-urlencoded, and the URI query as body.
  The request body access directive is enabled. No reference instrumentation.
- Minimal transaction: body birch_a=bronze, phase-two ARGS-2-literal.conf.
  Native callback/retained data ARGS:birch_a~bronze and TX.last ARGS:birch_a;
  Rust ARGS:/^birch_/~bronze and TX.last ARGS:/^birch_/. ARGS_POST likewise
  loses original physical identity with append, whereas its noappend control
  agrees for this matrix. Combined ARGS noappend produces no pattern message.
- Diagnosis: body selectors share the evaluator's physical-name fallback after
  standalone selector gates stop applying. Combined ARGS additionally disables
  the compiled single-pattern path outside query scope; fallback resolution
  does not select these body patterns. No claim that changing identity alone
  fixes body dictionary ordering, captures or action scheduling.
- Disposition: preserve separately rather than expand a measured query-only fix
  into unmeasured multi-source scheduling. Requires independent follow-up and
  permanent passing regression before closure. Task T-2724; PR pending.
- Additional limit: phase-two query-only combined ARGS patterns also differ
  (after/ARGS-2-*.{native,rust}.out), without FORM=1. Phase-one-only predicate
  projection is deliberate; this record preserves that later-phase residual.


## T-2754 implementation and fresh evidence

- Baseline: `f54d116d7adcbf54aee3765fcb26077047aaddc9` (#1314), merged
  with `merge_base` before work. Production checkpoint:
  `07557d87bdf6c752067c6bccaba3a4295e40128a` (subsequent changes retain
  the phase-one-only bare-ARGS metadata policy and add error-path evidence).
- Root cause confirmed: compiled combined ARGS selection was deliberately
  disabled outside standalone phase-one query mode; separate query/phase gates
  also controlled physical-key projection, original-pattern grouping and final
  retained context. All are needed for selection plus unequal-value effects.
- General repair: ordinary positive value slash selectors use existing compiled
  source selection independent of phase/body presence. Original-pattern matches
  keep grouping and captures; appended argument selectors keep suffix order and
  physical member names. Existing phase-one GET+TX append identity stays intact.
  No test-input recognition, API/dependency change or name-family regrouping.
- Evidence: `verification/phase-two-argument-pattern/` exact clients, rules,
  inputs, replay command, raw paired results, versions, independent-review/Safety
  inventory and bilingual scope report. Baseline/initial repair raw artifact:
  `a31e0efa-a5a3-49ab-86a6-b2cfd6346a70` (hash in README).
- Baseline matrix: 8 of 30 fixture files differ. Expanded repaired matrix:
  36 fixture files / 540 paired transactions agree in measured public API
  observations. Three missing-update-operand rules rejected on both sides.
  Comparator known-answer/negative controls pass; not a random campaign.
- Permanent grouped regression:
  `target_update::combined_args_append::phase_two_argument_pattern_*` covers
  identity, effects/captures and load-error controls, all three value families,
  no/literal/pattern append, query/form, decoded/repeated/interleaved/case keys,
  unequal values, misses and independent empty transactions. Existing phase-one
  tests retained unchanged. See report for actual commands/revisions/results.
- Exclusions HELD: chains/multiMatch/negation, mixed query+form scheduling,
  cross-family/non-argument/TX appends in this new scope, JSON/XML/upload,
  non-ASCII/locale generalization, byte-reference offsets, audit/persistence,
  full official/CRS suites and integrated random verification. Name-family
  grouping remains #1326 scope. None are marked passed or compatible.
- Independent revalidation and dedicated Safety are pending; do not close this
  record based on implementer evidence. PR publication/head recorded in task.

### Current-main replay

- Implementation SHA `7c0201cb9eab341e915ab2661767cca2a9059d96` integrates
  main `5074789f3`; retained metadata conflict preserves aggregate-argument,
  updated-pattern and legacy branches in priority order, plus main name context.
- Original expanded paired matrix rerun: 36 files / 540 transactions agree,
  three load-error controls rejected on both sides; known-answer/negative
  comparator controls pass. Raw artifact `b134830b-55f9-41f6-80af-b780c640ab32`.
- Targeted tests, workspace (§2.1), nightly fmt, affected all-target Clippy pass
  in job `job-0000000000004827`; fresh uncached offline locked vendored build
  passes (artifact `4709cc3a-83bd-49a5-81cf-a87645fc5a8b`). Initial clean index
  failure and resolution are preserved in bilingual replay report.
- Exact commands, versions, raw log IDs/hashes and limitations:
  `verification/phase-two-argument-pattern/README{,.zh-CN}.md`.
  These are implementer observations; independent exact-head review/Safety
  reassessment pending. Status remains open; all prior HELD scope remains HELD.
