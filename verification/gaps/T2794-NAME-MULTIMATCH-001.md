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

## T-2882 author follow-up (OPEN pending independent confirmation)

Baseline `960803a7f41c46230d80b8ed88a07e58c821bc21` contains #1368 and T2804.
The original `one`, `two`, `case` reductions still differ; `negative` agrees.
The missing general behavior is suppression of unchanged adjacent transformation
rounds for physical argument names. The request-variable evaluator already does
this for methods/headers but not argument-name families. This is distinct from
argument-value callback replay (T2782-ARGS-MULTIMATCH-DELIVERY-001).

Author implementation `812b2aad292fc66d8e73ea2cc03c311281ad1856` extends that
per-physical-candidate gate to ARGS_NAMES/ARGS_GET_NAMES/ARGS_POST_NAMES. It does
not globally deduplicate subjects or discard non-adjacent repeated results.
All 21 deterministic public-API paired cases agree after repair (9 before),
including changed/unchanged/return/duplicate/empty/nonmatching/negative controls;
callbacks include each round's TX counter and physical identity. Original four
name reductions also agree. See `verification/argument-name-rounds/REPORT.md` and
permanent native snapshots with grouped `request_fields::argument_name_rounds`
regressions. Original evidence remains retained. No Gap closure is claimed;
independent review/confirmation and broader chain/union/update coverage remain.
