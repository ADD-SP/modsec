# T-2698 independent FAST §5.1 mainline comparison

## Endpoint and independence

Measured **fbd2c7def48a16456ada9a9e8ab03be842e29c8d**, merge #1291, parents
fe6c832352647d388fe378bfca5f8def82a48df1 and
f1d60529f64decfd4380f1294a13e76e907c7037. Git and read_pr agree on #1291's
merged head. Prior main endpoint is fe6c8323; no BEFORE execution is claimed.
I did not implement or design the repair. Both clients and new inputs were
written independently in /tmp; no author client, author test or prior suite
archive was consumed. Only current public API declarations, public design/gap
summaries and PR metadata were consulted. No repository changes, external
traffic, security testing, official-source modifications or instrumentation.

## Reference and builds

Appendix A archive SHA256 matches
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
1,457 archived C/C++ header/source/lexer/parser files match installed build
source bytes; zero changed/missing (reference-source-check.json).
pkg-config and native runtime report v3.0.17; native links /usr/local library.
provenance.txt records compiler/tool versions, library hash and runtime link
paths. reference-components.txt records available build macro and static link
components; Cargo.lock records Rust dependencies. No environment dump taken.
Inherited Cargo settings used unchanged; no RUSTFLAGS override or cargo clean.

Rust client production dependency built from the exact /workspace revision.
Final command `cargo build --manifest-path /tmp/t2698/Cargo.toml --locked --offline`
passed. Initial external manifest lock adaptation used --offline without --locked;
subsequent/fresh-container builds used the retained lock with --locked.
C++ `-std=c++17 -Wall -Wextra` final build passed. Initial C++ attempt failed because
LogProperty is in namespace modsecurity rather than ModSecurity; fixed client and
rebuilt. Both logs preserved, no failed chain invalidates successful Rust build.
No repository test suite, Clippy or repository formatting check was run/claimed.
This is temporary-client integration evidence, not PR gate/safety clearance.

Also built and reran the clients in fresh default scratch container
c93c16c6-60d6-44ec-bee3-a8e09ab3056f, verified checkout SHA above. It reused
permitted caches (not clean=true). Source clients compiled there; all raw result
files were byte-identical to first run, before adding the final minimal T2689
case. That case and all observable checks also passed/reproduced there.
Scratch logs/raw results are in scratch-results.tgz; executable/build artifacts
are intentionally omitted from this source-only evidence bundle.

## Coverage and result

53 paired directed transactions: 16 fresh URI variants x no update / update by
message adding missing-or-present literal / update by message adding a pattern,
plus 3 recorded-shape contrasts and 2 known-residual transactions. Same compiled
rules reused for each per-configuration ordered transaction sequence.
**44/53 equal ordered callback+retained+TX-read projections; 9 differences.**
This is a directed bounded comparison, not random-validation credit.

Fresh coverage: different physical keys and unequal matching values, both URI
orders, unequal alternative values, equal-valued distinct names, repeated and
interleaved occurrences, first nonmatching occurrence, case and decoded names,
successful appended candidate, absent appended candidate, original-only/miss/
empty URI, subsequent assignment and phase-1/phase-2 reads. Empty/fresh requests
following matches show no TX last-value leakage. Same-rule singular and plural
macros, setvar count/last/walk, later snap assignment, phase-two consumer,
callbacks/retained messages and direct TX reads were retained.

The original *recorded shape* crate_37=PAPAYA with absent appended target agrees,
as does a fresh second matching crate_84. This restores the ordinary original
key/value shape from T2202's public gap record, not a claim that the exact old
full fixture was read or rerun. Unequal-value forward/reverse multiple-match
controls independently confirm #1291's intended retained singular correction.
All 3 configurations agree on those forward/reverse controls.

Per-configuration full-stream equalities:
- none: 14/16;
- literal: 13/16;
- pattern: 13/16;
- recorded: 3/3;
- recorded T2689 shape: 1/2.
summary.json names every differing transaction. Raw originals and normalized
rows/diffs remain under raw/. Normalization only selects named common fields;
no time, ID or value is silently rewritten.

## Differences and manual minimization

### T2698-NONSEL-ORDER-001 (new pattern manifestation; root not proven)

Full input: `/field?parcel=amber&reed_a=copper&reed_b=silver`.
Occurs with no update and both update forms (3 differing transactions).
Reduced to **one ordinary rule**, no TX assignment and no update in
inputs/minimal.conf; `/f?parcel=&reed_a=copper&reed_b=silver` still differs:

- native singular: ARGS_GET:reed_a / copper; plural macro: ARGS_GET:reed_b / silver;
- Rust singular: ARGS_GET:reed_b / silver; plural macro: ARGS_GET:reed_a / copper.

Deleting `parcel=` makes both agree on reed_b/silver; replacing parcel with x
also agrees. Thus an unrelated non-selected name changes native original-pattern
ordering. The full fixture also differs in TX last/walk and subsequent reads.
This does not require repeated physical names and is **not** the recorded
T2689 adjacent duplicate TX-only mismatch. Related existing root candidate:
ARGS-GET-DISTINCT-ORDER-001 already records that first-seen approximation fails
for native dictionary order, but its declared scope is bare ARGS_GET. Preserve
this as a pattern/update manifestation, pending source/root investigation;
do not assume a new independent root or close the existing record.

### T2698-NONMATCH-FIRST-001 (new retained/plural manifestation)

Full input: `/field?reed_b=skip&reed_a=silver&reed_b=copper`.
Occurs with all three update configurations (3 differing transactions).
One-rule reduction: `/f?reed_b=&reed_a=silver&reed_b=copper` using minimal.conf.

- native singular: reed_a / silver; plural macro: reed_b / copper;
- Rust singular: reed_b / copper; plural macro: reed_a / silver.

Removing the leading nonmatching reed_b occurrence makes both agree on reed_b.
Only two candidates match; the first physical occurrence of one name does not
match. Full fixtures additionally disagree on TX last/walk and later reads.
May share source-name ordering root with T2689 or distinct-order work; evidence
is insufficient to merge root IDs. Unlike the recorded T2689 case, here retained
singular and plural macro results themselves differ, including without update.

### Recorded adjacent T2689 residual (not new; independently reproduced)

`/grove?fern_a=pear&fern_b=plum&fern_a=pear`, absent appended literal:
retained/callback singular **agrees** on fern_b/plum, while native TX walk is
seed/a/a/b and Rust seed/a/b/a; last is native b vs Rust a, count 3 on both.
The fresh reed_b/reed_a/reed_b unequal-value variant differs the same way for
literal/pattern updates (2 transactions). No-update variant agrees.
Together these account for the other 3 matrix differences.

Reduced inputs/minimal-t2689.conf drops count/walk and phase two, leaving a
single setvar:tx.last plus one later read. Both retained first messages say
ARGS_GET:fern_b, but the later message is native fern_b vs Rust fern_a.
This matches T2680-QUERY-PATTERN-INTERLEAVED-TX-001 / assigned T2689 boundary.
No claim this was introduced or intended to be fixed by #1291.

All original failures, structural reductions, deletion/replacement controls,
raw observations and commands are retained. Seven reduction/control runs and
one minimal T2689 run are separate from the 53 matrix transactions, not counted
as new random comparisons. No regression-vs-prior-main classification is made.

## Observables, normalization and limits

observable-checks.json: 61 paired transactions including reductions, both phases
return success/Continue, no intervention; retained phase/rule association,
severity, ordered tags, callback-vs-retained rule/message/data agreement and
transaction ownership checks pass on both. Native callbacks use original
RuleMessage API; Rust uses public Observer metadata. Native messages' transaction
references checked against owning transaction; Rust opaque tokens unique across
reused-rule transactions and retained contexts checked against owner. IDs are
not cross-engine compared; TX ordinal and URI preserve identity in output.
No two transactions are combined. Logs retained ordered with exact ASCII values.

Plural evidence means actual MATCHED_VARS_NAMES / MATCHED_VARS macro expansion,
not a claim those scalar macros enumerate every plural member. @rx reference/
operator explanation is preserved on native; Rust currently has no equivalent
@rx MatchReason projection. Full regex byte-span/highlight equivalence is not
claimed. Audit explicitly Off; no audit file or debug-log equivalence claimed.
No blocking/redirect action, capture, persistence, chains, multiMatch, transform,
response, body or later-phase original-pattern selection was tested. Status
absence only is compared, not intervening statuses. No safety conclusion.
No complete §5.3 conformance or universal order claim follows from these runs.

## Reproduce

Unpack source bundle so files are /tmp/t2698; checkout exact SHA at /workspace.
Run reproduce-commands.txt (sources and Cargo.lock included). commands.json and
minimize-commands.json preserve full argv/inputs and successful exit status.
For minimal T2689 invoke each client with inputs/minimal-t2689.conf and
`/grove?fern_a=pear&fern_b=plum&fern_a=pear`, retain .out/.err under raw/.
Then run check_observables.py. Installed Appendix A library is used unmodified.
Repository remained clean. Gap-file editing/permanent regression adoption is
outside this no-repository-change assignment; Driver should retain this evidence
and dispatch focused root investigation/registration rather than close all
original-pattern contexts based solely on #1291's ordinary two-name controls.
