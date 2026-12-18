# Standalone count multiMatch rounds (T-2863)

## Design and scope

Already-admitted standalone `&ARGS_GET` / `&ARGS_POST` count rules now retain each
successful operator invocation, its owned transformed subject and its capture
ranges. The existing round dispatcher publishes captures before ordinary TX
assignments and callback/retained logdata expansion. Negation applies per
invocation, not to the aggregate. A later return to an earlier subject remains a
separate round. Byte-preserving case/trim transformations suppress a new round;
`length` always applies, including `1 -> 1`, matching pristine v3.0.17.
`t:none` resets the effective transformation list.

This is a bounded repair, not completion of all multiMatch semantics. The paired
scope is built-in length, hexEncode, hexDecode, lowercase, reset/no-transform,
literal regex/numeric/string predicates, named/pattern counts, phase-two form counts,
capture, pass/log, and ordinary TX
setvar/readback. No compiler admission is expanded. Chains, dynamic operands
changed by same-rule actions, custom transformation application flags, disruptive
round stopping, other count families, and updated targets (#1381) are excluded
from the compatibility claim. No public API, dependency or FFI change.

## Original, reduction and relationship

`original/multi.*` preserves public #1380 verbatim at
`9a5037de943a0039640f5f1d78b19945a8bd4aa3`, discovered on main
`76eb179f4bd72b3ab0df65c68835918d9baace9c`. Native emits `2|2|2`, then `1|1|1`
for count two; baseline Rust only emits the latter. For count one native emits
two equal `1|1|1` records: applied transformation, not byte inequality, determines
invocation. `original/provenance.txt` identifies the granted public archives.
The reduced self-authored `inputs/reduced.conf` amplifies the same defect with
hex transformations and an increment: native count three vs Rust one.
`before/reduced.*` is from assigned main
`24d73d9730f3d96bb6293a319bbc9e3005220505`; `after/` is repaired output.
Original and reduction are benign synthetic local inputs, not official tests.

`related-tx/` preserves five outstanding public #1379 fixture/observation sets at
`f3010efe7a4393c5fc92a095ae6f34b306f51afe`. Those fail earlier: Rust rejects
TX-count multiMatch at load, whereas native accepts and logs rounds. Their
immediate cause is a separate admission guard and a separate TX-count evaluator;
this repair does not alter either or claim those five differences resolved.
T2857-COUNT-MULTIMATCH-ROUNDS-001 remains OPEN pending independent confirmation
and merge; no author self-closure. The historical ordinary non-multi capture
allegation is not this defect and is not claimed reproduced here.

## Reproduction

From repository root in the Appendix A image:

```sh
OUT=verification/count-multimatch-rounds/after verification/count-multimatch-rounds/reproduce.sh
python3 verification/count-multimatch-rounds/compare.py verification/count-multimatch-rounds/after
cargo test -p modsec --test request_count --locked --offline standalone_count_rounds
```

The script uses installed pristine v3.0.17 public APIs, with no instrumentation
or external traffic. Native source archive checksum, compiler versions and
inherited Cargo configuration are in `provenance.txt`. `pkg-config modsecurity`
is 3.0.17; native raw stderr contains the runtime version banner. Production Rust
does not link ModSecurity. Clients were copied from the already-present
regex-count-admission scoped client, and Cargo compiler-artifact JSON selects the
actual executable rather than assuming a target directory. Standalone clients
use their existing locked dependency set; the workspace lockfile is unchanged.

The deterministic comparator checks load acceptance, both phase returns,
non-intervention, callback and retained records/order/logdata, TX readbacks,
transaction identity ownership, severity/tags. It separates the metadata stream
because native interleaves it while Rust prints it after retained records. Raw
reason wording/offsets are retained but not compared. Unknown observations fail
closed. Known-answer mutations cover dropped callbacks, changed captures, stage
errors, transaction association and unknown fields; one invalid regex pair
checks rejection. This is author evidence, not independent verification or
formal random coverage. Audit/debug/file-output semantics are outside this
minimal client's observation scope.

## Safety and dependencies

Changed safe path: `modsec::evaluate::request_headers`, RequestCount branch.
Owned vectors carry subjects and capture ranges to the existing round scheduler;
there are no pointer/lifetime/destructor/Send/Sync contract changes. No new or
modified project `unsafe fn`, block or impl. Regex execution indirectly exercises
unchanged `pcre2` / `pcre2-sys` FFI through `match_regex_operand`; this indirect
backend scope must be independently checked by Safety, not dismissed as safe
because the changed lines contain no unsafe. Existing project geo/detector FFI
is not changed by these synthetic regex/numeric fixtures. No dependency or lock
change; §6.2 new-version admission is not applicable. Broader backend or project
safety and final coverage thresholds are not established by these checks.

## Current-main integration

Integrated main `9d01e573471eb41a2fe7445063a06630e4d5daa3` without
changing either side's assertions: the standalone round module and mainline
TX-capture, TX-multiMatch and target-update modules all remain registered in
`request_count`. The Gap retains its mainline discovery and author repair
sections and remains open pending independent confirmation.

The trailing space in `after/invalid.native.out` is pristine native diagnostic
output, intentionally retained byte-for-byte rather than silently normalizing
raw evidence. It is not source formatting; new source must remain whitespace-clean.
