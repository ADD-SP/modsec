# Ordinary query/method replay: composition with main 73d216d

## Endpoints and design

Production merge checkpoint: `47debaad68f63a0687f992ffb361c0cd7459437b`.
Parents: PR `ea4a474d5ef6c0d37b2b39c32d3392a2ab5eca6b` and public main
`73d216d06323b6a99ecdd6a8203b44aeaeb3c793`. Authorized public checkout
T-2481 was verified by the author at exactly that main SHA. Swarm `merge_base`
imported main normally; no force push, provenance substitution or rewritten
history. Only `evaluate.rs` conflicted (six regions).

The resolution uses main's complete evaluator scheduler, retaining its
chain-starter suspend/commit/resume and whole-rule multiMatch rounds, method
observation, prior singular matched-state handling, and header plural projection.
The scoped PR increment is reapplied at the ordinary candidate boundaries:

1. Track ordinary mixed replay independently from chain scheduling.
2. Admit multiple named GET/POST keys plus method only under `!is_chain && !multi_match`.
3. Reverse each successful named key's candidate contexts with paired captures,
   preserving selector declaration order (do not reverse the union).
4. Retain metadata from the last ordered successful mixed candidate; keep the
   original fallback for other rule classes and preserve prior transaction state.
5. Replay ordinary contiguous TX blocks, not the whole action list or a new round.
6. Keep main's action scheduling, plural projection and chain completion unchanged.

Final capture publication remains independent from metadata selection. There
are no new dependencies or public APIs. The only net production difference
from imported main is the ordinary evaluator increment, not chain broadening.

## Permanent tests and bounded outcomes

The shared `chained_rules` binary preserves the assigned exact public cases,
multiple/missing-key/order/capture controls, scalar TX and existing chain controls.
The new `mixed_query_replay_composes_with_early_chain_and_whole_rule_rounds`
combines main's original starter fixture with ordinary multi-key/method replay
and a separate scalar-method multiMatch rule. Each TX value, chain message,
ordinary message, final capture, ordered trace, round logdata, later gate result,
and phase-2 readback is asserted separately. Both open and closed late gates run
as fresh transactions on one loaded ruleset. No assertions were weakened.

An inherited ignored test documents a distinct **interior chain-member**
multiMatch native difference (CHAIN-QUERY-MULTIMATCH-001); it is not a pass and
is not newly ignored by this PR. Starter composition does not close that gap.
The public-source comment #1090/#7801547453 was fetched in full this turn,
paging to null (5/5 discussion items); exact public input provenance remains in
FOLLOWUP-227940-227941.md and the retained shared fixtures.

Participating Designer's production-checkpoint AFTER: 19 successful invocations,
151 transactions, 755/755 ordered phase snapshots equal retained unmodified
3.0.17 observations, 3015/3015 separate assertions. Native and BEFORE were not
repeated. Actual fork BEFORE remains 521 equal / 234 different out of 755.
This is author evidence, not independent verification. Source and input hashes
are retained with the endpoint-specific bundle. No whole-engine claim.

Checks are recorded separately with commands/raw outputs in the final delivery
receipt; targeted initial composition: `cargo test -p modsec --test chained_rules
--locked` at production checkpoint source: 77 passed, 1 inherited ignored.
New composition test at test increment: 1 passed, 78 filtered. Clean container
(no preheating/shared sccache), exact production checkpoint: `cargo build -p
modsec --locked` passed. Inherited Cargo settings were used throughout.

## Safety applicability (supersedes historical no-impact wording)

No unsafe declaration/block/impl is edited by the net increment. However,
retained metadata and selector dispatch indirectly reach the project-authored
CXX boundary `modsec::header_bridge::ffi::header_indices`, safe adapter and
consumers `modsec::variables::{collection_indices,headers,header_names}` and
`RequestVariables::request_header_projected`. These are affected §6.4 objects;
ordinary tests and old safety reports do not substitute for independent exact-
head Safety. Driver was alerted at composition start. No new caller obligations
or bridge contracts are introduced. Dedicated current-head reporting remains
required before merge.

Limits: finite isolated synthetic ordinary fruit-label pass/log inputs via safe
public interfaces and released unmodified native source only. No external
traffic, intervention calls, instrumentation, official-suite execution, security
probing, or claims for arbitrary selectors, host overrides, case-variant keys,
negative operators or mixed multiMatch. Historical fixture bytes/inodes absent
from the public comment are not claimed reconstructed.
