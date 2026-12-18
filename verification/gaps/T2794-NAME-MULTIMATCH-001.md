# T2794-NAME-MULTIMATCH-001

- Category: semantic difference; OPEN, not repaired by T-2794's ordinary-value slice.
- Original discovery: T-2787 on `da3a5173b552570f4a17e6f3c827643c5d0917cb`,
  published artifact `adfb0919-4a65-4009-86e8-abdc29576433` (SHA256
  `3b2006642db0125384e902fdaa33fcbe97e08dc8f4d7a99cffceb1b1041ef5f1`).
  Independent verifier's conclusions are preserved, not superseded here.
- Author independently replayed the public reductions at
  `e6c6132b74fc2b4444e8d0e1582730ca4e394c74` and
  `80c4e043b191833d491b36569ef40bcb5519b34d` against unmodified v3.0.17.
- Minimal: `reduced-name-multi-one.conf`, `GET /grove?aster=pear`.
  Native TX hits=1, Rust=2. `two` and `case` variants also differ; `negative`
  agrees. All accepted and completed both reused-ruleset transactions.
- Evidence: `verification/appended-args-semantics/t2787-followup/` contains exact
  configs, URI/body manifest, before/after stdout and stderr, public-API clients
  and `reproduce.sh`. Both versions remain different after the ordinary-value fix.
- Classification: name collection multiMatch transformation-round multiplicity,
  distinct from appended-selector ownership/identity. No append exists in the
  minimized rule; ordinary name-source grouping (T2770) explicitly excludes
  multiMatch. Exact root and general correction remain HELD; not attributed to
  #1336 without evidence. Related: T2770-NAME-SOURCE-GROUP-001,
  T2794-APPENDED-ARGUMENT-SEMANTICS-001.
- Permanent reproducer retained; no passing regression or repair claimed.
  General name multiMatch tests/independent fix validation remain HELD.
