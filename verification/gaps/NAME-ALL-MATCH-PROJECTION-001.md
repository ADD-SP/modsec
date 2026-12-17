# NAME-ALL-MATCH-PROJECTION-001: ordinary all-match field-name message

- Category/status: pending investigation; observable message discrepancy.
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
