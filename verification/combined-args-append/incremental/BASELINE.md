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

## Second incremental integration (requested after #1318)

Prior reviewed head: `b30040a7426db4b14daee6e892037bda89e27c3d`.
New actual main: `0a7b7ffcf4ed33d18b02a5bb3edc210acf525a09`.
Clean merge commit: `111585af27119fb34145d01711d7eb83fb21c029`.

Inspected full file/semantic delta `58df8578..0a7b7ff`, including first-parent
merges #1317, #1318 and #1320. #1318 is the only production delta:
`TransactionState` setvar expansion in state.rs now resolves the case-insensitive
REQBODY_PROCESSOR_ERROR macro from the existing transaction-local optional bool
(empty/0/1). It does not alter MATCHED_VAR expansion, candidate selection or
query context policies, but shares the macro expansion loop used by our TX
readbacks. Therefore target_update, message_logging, the complete
ordinary_macro_setvars target (including #1318's new processor_error_copy module),
request variables and section 2.1 are rerun on the integrated head, along with
fresh query-only native/Rust clients, fmt and affected all-target Clippy.
#1318 also adds its example, regressions and evidence; these are retained.
#1317 changes only verification/reference-regression replay utilities and adds
modsecurity-regression execution tooling/docs/tests. #1320 changes unit-replay
transformation execution tooling and Gap/docs. Neither is imported by engine
code or invoked by our public clients. No verification utility result is claimed
for those tools in this integration.

The interval changes no dependency, unsafe block/function/impl, FFI boundary or
safety-dependent invariant. The new macro branch reads existing safe state and
extends an owned output buffer; no affected unsafe/FFI objects identified.
No conflicts occurred. Original repair evaluate.rs/compile.rs/target_update.rs
remain unchanged. Earlier baseline evidence and original independent reviews
remain attributable to their own revisions, not a substitute for this rerun.
Body/form/phase-two and wider scopes remain HELD/open for T2754; a new
workspace-wide run is HELD, not represented as passed on this head.
