# NAME-ALL-MATCH-PROJECTION-001: ordinary all-match field-name message

- Category/status: semantic difference; author repair implemented, independent recheck pending.
- Discovered on main: `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`.
- Scope: explicit request-body access On, engine On, audit Off; ordinary valid
  in-memory multipart text only; no files/uploads, malformed inputs or traffic.
- Reduced input: two fields `mint=green` and `sage=`; one phase-2 public rule:
  `SecRule MULTIPART_NAME "@rx .*" "id:255799,phase:2,pass,log,msg:'selected=[%{MATCHED_VAR}]'"`.
- Native 3.0.17: `selected=[sage]`. Rust: `selected=[mint]`.
  Both load successfully and process successfully; no-body control emits neither.
  Two body transactions on the same ruleset each reproduce the difference.
- Broader fresh observation: same difference on bare ARGS_POST_NAMES and in later
  phases 3/5; 12 differing messages among 48. Counts and retained name macros agree.
- Evidence/full and reduced inputs: `TEXT-FORM-HOST-READBACK-001/`, including
  original/reduced stdout, clients and `reproduce.sh` commands.
- Root cause: not investigated or attributed to any PR. Do not infer host slice
  order compatibility from this rule-level message. Not a name-readback API gap.
- Repair/recheck: none; open. This increment only documents existing readback.


## T-2565 integrated A2 follow-up

- Fresh fixed baseline: `edc150fff08b023144f65b0ad53e58c794a5eb8b`.
- Original evidence above is retained unchanged. New reduced A2 input reproduces
  native sage / MULTIPART_NAME:sage versus Rust mint / MULTIPART_NAME.
- Adjacent ARGS_POST_NAMES bare/literal and later-phase macro readbacks now
  agree in this new ordinary text scope; do not reassign their original symptom
  as a new gap or infer that all historical variants are resolved.
- Cause: missing bare MULTIPART_NAME physical identity and singular dictionary
  group projection in the evaluator. Reuse the existing safe name projection;
  preserve physical occurrence/getter order.
- Fresh inputs, actual before/after observations, commands, versions, boundaries
  and bilingual report: `NAME-ALL-MATCH-PROJECTION-001/`.
  Four inputs, phases 2/3/5, two fresh transactions each: 108 messages agree
  after the author repair. Permanent grouped regression added.
- Repair version and independent confirmation: pending PR exact-head review.
  Status remains open until independently confirmed. Pattern selectors, chains,
  multiMatch, uploads and untested variants are not resolved by this evidence.
