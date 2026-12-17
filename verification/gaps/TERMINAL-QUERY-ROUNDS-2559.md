# TERMINAL-QUERY-ROUNDS-2559

- Category: semantic difference; status: closed for recorded ordinary terminal TX/capture rounds.
  Independent integrated confirmation and permanent-regression evidence are indexed below.
- Task: T-2559. Discovery: public #1227 comment #7820582525 cases 1 and 2,
  originally measured by agent-6069 at 029c38c1a8ea14c5784d2d21f04437e06ff6f96d.
- Fresh confirmed integrated baseline: 1aecb789e298e4276db34a365a5c678b9045542d.
- Root-cause association: terminal scope extension of INTERIOR-MULTIMATCH-001's
  member-round scheduling, not a duplicate independent root cause. Its explicit
  terminal exclusion left terminal TX actions single-shot and omitted empty
  records. INTERIOR-STRUCTURED-CALLBACK-2541 / #1227 corrected interior channels,
  not this excluded terminal scope. T-2560 separately owns public case 3's
  standalone ordered-message scheduling; no closure or implementation claimed here.

## Public original, reduction and fresh observations

The adjacent evidence directory preserves the exact publicly printed case 2
configuration, the exact case 1 description (no exact case 1 source was published),
our fresh identity/no-transform reductions, non-multiMatch control, interior
control, fresh native public client, complete ordered stdout including every empty
record in both modes, fresh Rust public client results before/after, commands and
allowlisted versions. `public-source.txt` distinguishes public original observations
from our fresh author self-tests. No original archive or historical client was
accessed; none of this replaces independent verification.

For `Prune /garden?bloom=Azalea&bed=Moss`, unmodified native 3.0.17 delivers and
retains two empty starter-owned records, `azalea / 2`, then `continued / 2`.
Baseline Rust omits both empties and returns 1 in both completed records. Identity
and no-transform reductions each retain one empty native record missing in Rust.
Lowercase input contributes one changed-adjacent round, not two. Nonmatching Fern
produces only the independent continuation with empty TX echo. Positive / lowercase
/ nonmatch / positive transactions reuse one compiled ruleset without TX leakage.
The no-multiMatch and interior controls already agree; they remain unchanged.
With and without a callback, native retention is identical; callbacks do not
control retention. Only explicit delivery rows differ between the modes.

## Design and bounded correction

Reuse the existing member-round suspension/commit/resume dispatcher for terminal
positive single literal-key ARGS_GET string/regex multiMatch members. The same
predicate iterator evaluates operators/transformations once, already collecting
successful owned round contexts; do not reevaluate predicates or earlier members.
Commit each terminal round's ordinary TX/capture effects and empty record, then
resume parent completion exactly once. Keep starter ownership and member-position
observer attribution. Extend eligibility only where terminal member actions are
ordinary TX setvar/capture, retaining existing paths for other effects. This does
not add syntax, dependencies, APIs or special-case rule IDs/input labels.

Native released source `src/rule_with_operator.cc` around lines 287–350 executes
transformations, independent actions and `performLogging(..., false)` for every
successful round before the chain-child/completion gate. Its final completion
logging is separate. This reading explains the fresh public observations; no
instrumentation is used.

Permanent shared test target: `chained_rules::terminal_query_rounds` (5 selectable
normal/boundary/control tests). Every fixture runs both callback modes and four
fresh transactions. The safe Observer checks transaction/phase/rule/occurrence
association and equality of the entire delivered Rust RuleMessage with its saved
record; native equality projection covers every ordered row's ID/message/data and
all phase returns/intervention. Host TX state equals the later independent rule's
macro echo, including the empty nonmatch transaction. Prior #1227/#1154 regression
module `interior_structured_callback` is unchanged.

```sh
sh verification/gaps/TERMINAL-QUERY-ROUNDS-2559/run-native.sh
cargo test -p modsec --test chained_rules --locked terminal_query_rounds -- --nocapture --test-threads=1
```

Full native stdout is compared without normalization. Native textual stderr is not
an equality oracle and is not retained (it includes nondeterministic transaction
IDs); runtime version was checked as ModSecurity v3.0.17 (Linux). Empty native
message/data fields project to Rust None/empty. Additional metadata, rendered or
file audit logs, arbitrary member declarations, other selectors/operators,
non-TX effects and broad compatibility are not claimed. All examples are offline
synthetic pass/log inputs, no native error induction, policy, detectors, traffic,
security probing or instrumentation. Build/tests/Clippy/fmt receipts are separate
on the PR; inherited Cargo flags and locked dependencies are used.

## Section 6.4 scope inventory (author source inspection)

No directly or indirectly affected project-authored unsafe/FFI object identified.
The delta changes safe scheduling of already-owned round contexts through existing
safe TX assignment, Vec/RuleMessage retention and safe Observer trait delivery.
Operator and transformation evaluation, subjects, borrowing, resource lifetimes,
FFI wrappers, unsafe impls, contracts, dependencies and generic bounds are unchanged.
The terminal eligibility guard excludes other member-effect paths; no new route
into the project's FFI wrappers is added. Independent source inventory is requested
in addition to ordinary review; this is not a Safety report or safety proof.

## Public-evidence disposition (T-2582, 2026-12-17)

**Closed only for the recorded finite scope.** Fix [#1231](https://github.com/ADD-SP/modsec/pull/1231) is merged at PR head `8a118dd9a7536076acf2da488d288943ad435c3c`.
Independent integrated [receipt 7821046088](https://github.com/ADD-SP/modsec/pull/1231#issuecomment-7821046088) measures main `cd9d479feb2ea2ac08109d537347b224831c03c9`, not this documentation revision or a historical PR-head rerun.

Public #1227 cases 1–2 agree: identity yields empty, azalea/1, continued/1; transformed rounds yield empty, empty, azalea/2, continued/2. All 78 paired runs (39 configurations, both modes, four transactions each) agree, including later TX readback and isolation. This closes the terminal extension only, not all INTERIOR-MULTIMATCH-001 scope or standalone case 3.

Permanent grouped regression `chained_rules::terminal_query_rounds` and its assertions are documented in the original tracked record and public PR. Independent [review 6400149011](https://github.com/ADD-SP/modsec/pull/1231#pullrequestreview-6400149011) records regression assessment/checks; it is distinct from the integrated comparison. Original inputs, reductions, both observations, commands, versions and limits stay in their existing tracked locations above. The public integrated receipt indexes its immutable raw-output/source evidence; T-2582 did not open those artifacts or execute clients/tests. No evidence is relabeled as a new measurement.

Earlier pending-status statements describe author-time history and are superseded only by this scoped disposition. Excluded families and broader compatibility remain unverified, not passed or closed by implication. See the bilingual [layered compatibility note](../../docs/ordinary-delivery-compatibility.md) for cross-record scope and evidence IDs.
