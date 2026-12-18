# Original CRS predicates over stored local observations

`original_predicates.py` reads inert evidence only. It never launches stored
commands, a client, a hook, an HTTP service or a target tool. It does not change
an official fixture, expectation, source, profile or result. This slice consumes
the merged #1319/#1329/#1344 interfaces; no production engine code changes.

## Scope and design

The source reader re-ingests the exact original YAML bytes with the already
pinned pure ruamel.yaml 0.18.6 parser. `wire_adapter.bind` independently binds
complete local host inputs to source path/hash/test/stage ordinals, preserving
all original expectation nodes. Whole tests are atomic and source ordered.
The scorer requires exact agreement with the stored execution's input document,
MEX1 transport, source-to-execution mapping, unchanged load snapshots, successful
process completion, complete ordered phases, distinct transaction tokens and
matching TX/END boundaries. Callback fields are checked against their raw
payloads and current transaction. Missing, duplicate, reordered, truncated or
conflicting evidence holds both producers; no row is reassigned by rule ID.
The original stages lacking a binding are still reported, never silently skipped.
Checks are integrity/association checks, **not authentication of supplied data**.

The API `evaluate(present, original, log_ids=None, host_status=None)` returns
each original predicate independently, including held siblings. Tagged canonical
integer `expect_id`, singleton `expect_ids`, `no_expect_id`, and nonempty
`no_expect_ids` use presence/absence in a complete supplied channel. Duplicates
and observed order remain in the evidence. Null, absent and empty expectations
are not passes. A missing channel differs from an observed empty channel.
Scalar canonical HTTP status expectations compare to an actually observed host
HTTP result only. Lists, strings, booleans and noncanonical numbers stay held.
A failed predicate and a held sibling remain separately visible; the stage is
held, not a whole-stage pass or fail.

The pinned `/opt/crs-reference` profile supplies go-ftw 2.3.0 source
(`profile.json` pins archive SHA-256
`e5f94d980cd6d75e1f9ba07b6bc81126f4725b92ee37ef94c80877fdd3bbdd98`). Its
`runner/check_logs.go` SHA-256 is
`8a84893640cd974f03e971787740733b61674c31da0918ad5677f2535d42938d`, and its
tests SHA-256 is
`6179b8e60bffa56910a427362b62e681943fe9890c1a39db338e4bd5daa69614` (verify
against `/opt/crs-reference/SHA256SUMS`). The implementation uses `ContainsAllIds`
for `expect_ids` and `ContainsAnyId` for `no_expect_ids`; pinned tests cover
multiple IDs and a missing member. Therefore nonempty positive lists use
all-members semantics, not a per-element independent assertion. Regex/text
matcher behavior and other unsupported families remain held rather than
guessed. This pinned source evidence resolves the earlier combination-semantics
hold; it does not resolve unrelated report/observation limitations below.

## Real channel boundary

The stored execution bridge scores **public log-delivery callback IDs** only.
It does not turn retained messages into callbacks, callbacks into a complete
error/audit log sink, intervention codes into host status, or the supplied
response input into an observed HTTP result. Accordingly, original **official
assertions and compatibility remain HELD in every report**, independently of
conditional callback scores. The callback channel comparison preserves order
and duplicates and is separate from each producer's expectation score.
There is no claim to satisfy §2.2 or close an engine compatibility gap.
Native loader read receipts, official connector/termination, error-log marker
association, harness defaults/reflect behavior, cross-omitted-test persistence,
audit sink equivalence and unsupported source semantics remain held.

Nonempty plural predicates must be evaluated as the complete original
combination: every `expect_ids` member must be present and no `no_expect_ids`
member may be present. Per-element membership alone is diagnostic and is not an
original assertion verdict. Empty plural lists remain no-ops where the pinned
source contract establishes that behavior. In particular, a singleton
`expect_ids` is scoreable; other stage holds may still prevent an overall pass.

## Reproduce without executing clients

Use Python 3.13+ and the existing `../crs-source-reader/requirements.lock`.
The sole verification dependency is the existing pure parser wheel, SHA-256
`57b53ba33def16c4f3d807c0ccbc00f8a6081827e81ba2491691b76882d0c636`.
Install offline with `--no-index --no-deps --require-hashes` and a local wheel
source. No dependency or lock change is introduced.

```sh
python -m unittest discover -s verification/crs_offline -p test_original_predicates.py -v
python verification/crs_offline/original_predicates.py \
  /path/to/stored/source.yaml /path/to/stored/bindings.json \
  /path/to/stored/execution/report.json \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml > scores.json
```

Only read trusted-authorized local artifact paths. The supplied report remains
raw evidence; no stored argv is executed. JSON duplicate keys are rejected.
This one-source interface deliberately rejects unrelated entries in a broader
execution batch; it does not select a convenient subset or bypass stage order.
CrsHost's expanded corpus batch will require an explicit whole-batch bridge.

Known-answer tests cover positive/negative membership, duplicate occurrences,
empty/missing channels, status normal/boundary/error cases, mixed held/failed
predicates, complete ordered two-stage local transactions and raw association.
Fault controls include changed input/transport/hash, missing/failed producers,
reordered/missing/collapsed stages, wrong token/raw callback, phase errors,
unknown/truncated records and duplicate JSON keys. Synthetic controls are not
presented as original observed results.

Actual scoring of the retained #1344 ordinary artifact is recorded in
`../gaps/CRS-ORIGINAL-PREDICATES-001.md`. Retain that input artifact and new score
output together: their source revision differs from the scorer revision.
