# Incremental baseline assessment

Prior approved head: `898b92c2a5c194a6118307acbd70e58a425a4a99`.
Prior integrated base: `4bff7b2dfb254bfbd2fd28c54f1949606c565c62`.
Assessed main: `58df8578be9d04e5203055ee8bf0db462bc88a54`.
Actual clean merge: `f6909f9e5576a871d00d7bcd6c2a00df57c2bb30`.

## Actual intervening impact

`git log --first-parent 4bff7b2d..58df8578` and the corresponding full
file/semantic diff were inspected, not inferred from PR titles:

- #1308 (`d2672995`): concurrent_audit.rs adds opt-in HTTP-index snapshot/sink
  and absolute storage root resolution, plus tests/docs/evidence. This does not
  alter selector evaluation, query dictionaries or message/TX contexts. These
  fixtures disable audit and never opt into the filesystem sink. No sink I/O
  or external traffic is needed for this repair's incremental checks.
- #1311 (`577f0190`): ordinary-scope audit Gap documentation only.
- #1313 (`d5299ef1`): unit-replay source snapshot utility, self-test and README;
  not imported or invoked by the engine or the public clients used here.
- #1315 (`3a44711c811231d7eaf3ce4c4c279f67829a24f6`): statement.rs changes
  SecAction PEG fallback for terminal open numeric operands. Closed quoted
  SecAction remains the first grammar alternative. This is the only shared
  loading impact: our ordinary closed action fixtures and retained-context
  readbacks must still load and execute, so targeted regressions and freshly
  built public clients are rerun on the actual integrated head.
- Later #1312 (`58df8578`): crs_offline README only.

Production changes in the entire main interval are confined to statement.rs
and concurrent_audit.rs. No Cargo manifest/lock, compile.rs, evaluate.rs or
query regression file changed. `git diff --quiet 898b92c2 HEAD --
crates/modsec/src/evaluate.rs crates/modsec/src/compile.rs
crates/modsec/tests/target_update.rs` returned zero after merge. There were
no conflicts. Prior fix source and original baseline evidence remain intact.

## Verification scope and limits

Incremental commands/results are archived separately, bound to the integrated
head. Targeted query/context regressions, section 2.1, nightly formatting and
affected all-target Clippy are selected instead of another blanket workspace
run. Fresh native/Rust public clients use the committed original phase-one
query inputs and controls, with exact observations compared without simulated
reference behavior. Original clients and exact inputs remain in the parent
folder; job argv and environment/raw logs complete reproduction evidence.

Body, form and phase-two residuals: HELD, not executed in this incremental run,
not passed/completed/compatible; remain open for T2754. Broader chain/multiMatch
and unrelated official/full-CRS/random verification: HELD, no new claim.
Original error-path regression remains included; no official data or expected
results are modified. No full workspace rerun: prior evidence retained, current
incremental run does not claim a current-head full-workspace result.

## Dependencies and unsafe/FFI

This merge introduces no dependency changes. The main production delta is safe
Rust, with no unsafe declarations, blocks, impls or FFI contracts changed.
Our query repair still changes only safe evaluator context predicates; regex
invocation, ownership, lifetimes and unsafe-dependent invariants are unchanged.
Affected unsafe/FFI object inventory for this repair and integration: none.
No specialized Safety evidence is asserted; independent reviewers and Merger
must confirm impact. Prior approvals apply to unchanged fix scope, not an
unreviewed claim of general compatibility.
