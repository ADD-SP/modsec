# STANDALONE-MULTIMATCH-DELIVERY-001

- Category: semantic difference; status: closed for recorded ordinary standalone delivery scope; see integrated confirmation below.
- Task: T-2560; discovery: public #1227 comment 7820582525, case 3, observed on integrated `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`.
- Reproduced baseline: assigned `1aecb789e298e4276db34a365a5c678b9045542d`; regression/evidence checkpoint `fcca5e45792b8e15d98bdf404bc1b6c751216926`.
- Scope: ordinary positive standalone single-selector named-query/method/URI multiMatch request round delivery; no evaluation/scheduling change.
- Siblings: T-2559 (terminal chain rounds; separately owned); T-2547 / #1227 (original interior structured delivery correction). #1154 controls remain unchanged. This is not closure of those separate scopes.
- Deduplication: existing SCALAR-STANDALONE-MULTIMATCH-001 addresses successful URI round evaluation/capture scheduling, not the message commit gate. ACTION-LOG-FLAG-CASE-001 concerns ASCII flag parsing, not early multiMatch delivery. Neither is replaced.

## Observable difference and reduction

`STANDALONE-MULTIMATCH-DELIVERY-001/public.conf` preserves the exact public case-3 rule plus the explicit ordinary engine directive. It is already the reduced single-rule counterexample. On `/garden?bloom=Azalea`, unmodified native 3.0.17 delivers and retains `255610 / azalea`; baseline Rust delivers/retains nothing. Removing only `multiMatch` (`control.conf`) gives an agreeing empty native/Rust control. Callback registration does not change retained records. `public-7820582525.md` preserves the independently authored public observation, including its wider study's explicit limits. Only its case 3 is reproduced here; no private artifact or archive was accessed.

## Cause and design

Released source `src/rule_with_operator.cc` evaluates successful rounds and calls `executeActionsIndependentOfChainedRuleResult`, then `performLogging(..., false)`, before final actions. `RuleMessage::reset(true)` starts saving enabled; independent standalone multiMatch actions fill the message. The final ordered log actions occur later in `executeActionsAfterFullMatch`; `performLogging(..., true, true)` does not save multiMatch again. Rust used the final compiled delivery flag for the already-existing round commits.

Use a commit-time delivery gate for the existing positive standalone single-selector request-round dispatch. Leave its predicates, transforms, captures, TX effects, round count and order untouched. Leave final action flags and the legacy `messages()` projection untouched. `retained_messages()` and `on_log_delivery` now expose the earlier affirmative record. The event occurrence remains in `messages()` when present there, otherwise in `retained_messages()` as documented. Chain starters/interior/terminal members, SecAction and non-multiMatch paths do not use the new gate. Unimplemented multi-selector/negated and other round families are not claimed corrected.

## Evidence and reproduction

Adjacent directory contains fresh native public-API client; six complete configs; original public source; native stdout and native callback-free fallback stderr; complete before/after Rust stdout; baseline panic diagnostic; narrowly allowlisted versions; reproduction script. The Rust client is the permanent module `crates/modsec/tests/message_logging/standalone_round_delivery.rs`, registered in the shared `message_logging` test binary. Both clients reuse an immutable ruleset and create four fresh transactions (positive, lowercase boundary, absent control, positive repeat). There is no actual traffic or user data.

Run `bash verification/gaps/STANDALONE-MULTIMATCH-DELIVERY-001/reproduce.sh` from the repository root. It compiles against installed unmodified `/usr/local` 3.0.17 and compares native stdout exactly, then runs the Rust client. Native fallback stderr contains only these synthetic messages and nondeterministic IDs; it is retained raw, not equated with structured deliveries. The stdout projection omits timestamps and native-generated IDs entirely, preserves ordered rule/message/data, and compares observer and callback-free modes separately. Rust additionally checks phase/rule/transaction/occurrence association and legacy-view separation.

Author observations: baseline differs for public, transformed-round and URI fixtures in both registration modes; both non-multi controls and positive plain-log control agree. After correction all **6 configs × 2 modes × 4 fresh transactions** agree in the measured ordered delivery, retained record and phase outcome projection (not random-case counts). The two-round variant retains `count=1;capture=Azalea`, `count=2;capture=azalea`, then `continued / 2`; identity input retains one round, and absent input only the following action. Malformed flag operands remain load errors. These are author-side finite comparisons; the public report is independent discovery provenance, not an independent review of this fix.

Limits: no rendered-log equivalence, audit-file access, logging-configuration changes, chain-round fixes, external traffic, instrumentation, official/suite originals, detector checks or security experiments. No universal compatibility claim. Gap remains open until independent integrated confirmation and permanent regressions are verified.

## §6.4 affected-object inventory (author source-only assessment)

Zero directly or indirectly affected project-authored unsafe/FFI objects. The delta changes only safe booleans controlling existing ordinary message construction, owned retention and safe Observer trait dispatch, plus Rustdoc/tests/evidence. It neither changes nor adds predicate/operator/transform invocation, FFI, unsafe blocks, unsafe impls, borrowing or lifetimes. The newly reachable ordinary message expansion paths operate on owned byte/string state and safe extension traits, not project FFI. No dependency or Cargo.lock change. This is an affected-object inventory, not a Safety report or safety proof; any newly identified affected object must be escalated to Driver for independent Safety staffing.

### Reconciliation with #1233

Reconciled main `b47212a1793b97bc05815096dd9fbb539b2e69e1` without a
textual conflict. The imported change adds MULTIPART_NAME to existing safe
name projection; standalone delivery still uses its separate round-time gate.
The permanent `standalone_delivery_and_multipart_name_replay_remain_independent`
test composes all six ordinary garden fixtures with the public text-only
NAME-ALL-MATCH-PROJECTION-001 rules and four synthetic bodies. It compares
structured delivery, retention and the legacy view against isolated execution,
with/without an observer and two fresh transactions per ruleset. This checks
composition and isolation, not a new native reference for combined rules.
Both public clients' unmodified 3.0.17 comparisons are replayed separately.
No production, dependency, round scheduling or unsafe/FFI change is added by
this reconciliation. The existing narrow limits and open integrated gap status
remain applicable. Command:
`cargo test -p modsec --test message_logging --locked standalone_delivery_and_multipart_name_replay_remain_independent`.

## Public-evidence disposition (T-2582, 2026-12-17)

**Closed only for the recorded finite scope.** Fix [#1232](https://github.com/ADD-SP/modsec/pull/1232) is merged at PR head `ea59d158c21ff701d284095a5cbad35490f4ef36`.
Independent integrated [receipt 7821870830](https://github.com/ADD-SP/modsec/pull/1232#issuecomment-7821870830) measures main `5590e8479c82f6a1d4ad59ac2207a97659e7f812`, not this documentation revision or a historical PR-head rerun.

Public #1227 case 3 agrees: native-compatible retained/delivered azalea is present while Rust legacy messages() stays empty; non-multiMatch control stays empty. The 108 paired executions (54 inputs, both modes, four transactions, five phases) also compare ordinary text-form-name composition. This supplies the finite combined-reference evidence previously missing in review 6400523881; it does not claim broader multipart parity. Permanent composition regression is standalone_delivery_and_multipart_name_replay_remain_independent, documented above; earlier source-scope objection was withdrawn, not hidden.

Permanent grouped regression `message_logging::standalone_round_delivery` and its assertions are documented in the original tracked record and public PR. Independent [review 6400523881](https://github.com/ADD-SP/modsec/pull/1232#pullrequestreview-6400523881) records regression assessment/checks; it is distinct from the integrated comparison. Original inputs, reductions, both observations, commands, versions and limits stay in their existing tracked locations above. The public integrated receipt indexes its immutable raw-output/source evidence; T-2582 did not open those artifacts or execute clients/tests. No evidence is relabeled as a new measurement.

Earlier pending-status statements describe author-time history and are superseded only by this scoped disposition. Excluded families and broader compatibility remain unverified, not passed or closed by implication. See the bilingual [layered compatibility note](../../docs/ordinary-delivery-compatibility.md) for cross-record scope and evidence IDs.
