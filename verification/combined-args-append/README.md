# Combined query ARGS appended-pattern context (T-2724)

Initial baseline: clean bf61480a6a58eea5d512fc8faf834f632f78112b.
The selectable `target_update::combined_args_append_native_parity` fails there;
`before/regression.log` preserves the run (one test actually ran).
`before/` contains fresh public native/Rust query measurements, using the
installed unmodified v3.0.17 (source/archive and link checks in provenance.txt).
No native instrumentation. Inputs are local, ordinary inert synthetic requests.

The public clients and reproduce.sh retain exact inputs, commands and output.
The temporary Rust binary depends on /workspace/crates/modsec by path; it is not
a workspace member or production dependency. Original invocations used
/tmp/combined-native and /tmp/combined-probe/target/debug/combined-probe, with
each inputs/*.conf and the eight lines in inputs/uris.txt as positional args.
The first build was `cargo build --manifest-path /tmp/combined-probe/Cargo.toml --offline`.
Body checks additionally set FORM=1 and use phase-two configs with body access.
The final script also reruns the shared T-2713 variant matrix.

Only deterministic LOAD/TX/CALL/KEEP/TXREAD/IDENTITY rows are asserted by the
permanent tests. Phase outcomes are asserted separately as Continue. Native
return values, intervention, reason/reference, severity and tags are retained
raw, not rewritten. Full debug/audit/explanation equivalence is not claimed.

## Root cause

The compiler stores the original selector token plus appended selector indexes.
Compiled::append_positioned extends the compiled union at the new source
position; it neither renames nor loses the original regex. Compiled::select
selects physical argument occurrences by name (literal case-insensitive lookup
or compiled regex), retaining name/value/position. Combined ARGS draws from
combined_argument_slices; query-only ARGS and ARGS_GET see the same occurrences.
The evaluator reconstructs Value.key directly from Candidate.name.

The loss happens later: selector-count/target-update gates disable the
standalone combined-pattern projection. Three follow-up gates only recognized
ARGS_GET: physical name construction, original-pattern TX effect grouping, and
retained final successful pattern context. Thus the candidate remains correct
but its published identity becomes the selector token, and the retained value
remains the first match instead of the final dictionary match. TX/setvar replay
and later message expansion consume these incorrect contexts.

msg_physical_identity_indices marks *appended* ByMsg ARGS_GET selectors, not
the original pattern. Adding the original ARGS selector to that list cannot
repair the distinct effect/retained-context paths. No compile change is needed.
T2202's #1278 physical-name repair and #1291 retained-name repair were explicitly
ARGS_GET-only. #1306 correctly ordered query-only ARGS candidates but did not
broaden those prior context gates: this is a residual, not evidence of a new
#1306 regression.

The fix applies existing query-pattern context policies to query-only ARGS,
including appended patterns, keeping borrowed key/value association. Original
pattern effects remain a prefix; appended selectors keep declaration order.
No value-equality provenance recovery or special rule/input identifiers.

## Scope and limits

Positive standalone phase-one query patterns, without form arguments, chains or
multiMatch. Tests cover absent literal/pattern append, no append, ARGS_GET
controls, unequal values, reverse input order, decoded names, unrelated names,
misses, empty query, fresh transactions, matching appended selectors, plural
metadata, ordered TX writes, phase-two consumer, callback/retained association,
and rejected missing update syntax.

Body investigation: phase-two ARGS_POST+append and ARGS+append exhibit similar
physical-name fallback, but combined ARGS noappend additionally has a distinct
selection failure (standalone compiled-pattern fallback disabled outside the
measured query scope). Raw FORM=1 evidence is retained in after/*.form.*.
These broader body/form paths are not changed or claimed repaired here.

Shared T-2713 report 4738bf9d-96d8-4bce-b31d-83f518932d2d and bundle
8406540a-ce36-45bf-88de-762b35e9020a were read. variants/ contains its disclosed
six renamed configs and 16-request sequences, freshly rerun with these clients.

## Section 6.4 inventory

No new/modified unsafe functions, unsafe blocks, unsafe impls, FFI definitions,
contracts, dependency versions or unsafe-dependent invariants. All changes are
safe context projection/scheduling predicates over existing owned/borrowed
values. Existing regex selection/operator calls and their input/lifetime
contracts are unchanged; no additional FFI entry point or ownership path.
Affected unsafe/FFI object inventory: none. Ordinary tests are not a safety proof.

## Integrated verification

Main 4bff7b2dfb254bfbd2fd28c54f1949606c565c62 was integrated cleanly after
the initial baseline reproduction. The before/ files remain baseline evidence.
after/ is freshly rerun with the fixed integrated evaluator; variants/ Rust
outputs were refreshed after the appended-pattern physical-name repair.
The baseline and fixed query gates have the same source-candidate path.
Missing-update error is also measured through both public loaders.
compare.py checks the query outputs and the loader error; form differences are
explicitly excluded and separately registered, not counted as successes.

Additional bare combined ARGS controls exposed the same retained-context gate
when an absent target is appended: TX effects were already correct, but retained
text stayed on the first successful field. The retained dictionary projection
also covers that bare collection; all three bare none/literal/pattern controls
are kept in the permanent matrix. Query phase-two pattern and body paths remain
outside this phase-one repair. Missing-update native output starts with an
empty line; the rejection check trims leading whitespace, not error content.

Exact current-main reproduction was subsequently run in a default scratch
container checked out at 4bff7b2dfb254bfbd2fd28c54f1949606c565c62, with only
test/evidence files copied from this change (no production source differences).
`cargo test -p modsec --test target_update combined_args_append_native_parity
--locked` ran one test and failed. `OUT=/tmp/current-main
WORK=/tmp/current-main-probe bash verification/combined-args-append/reproduce.sh`
freshly rebuilt both public clients and ran all inputs and controls on that
exact production baseline. Artifact 02570f4c-5675-4757-8d69-fb706f971cc8 retains
raw outputs and commands. The minimal Rust output is
`CALL|879201|Birch|ARGS:/^birch_/~bronze`; native is
`CALL|879201|Birch|ARGS:birch_a~bronze`, with the same difference in readback.

Fixed revision f1034ce5bde9614570e290ac20432518ddcf7e1b passed targeted tests,
nightly formatting, affected all-targets locked Clippy and the locked workspace
suite in job-0000000000004768 (raw artifact
5136595c-2fed-4b72-bf83-2c21e44e4b9a). Clean-container locked production build
passed (artifact 27e64c39-42da-47b9-b415-4d765de7e118). These are author checks;
independent review/reproduction remain required.
