# Ordinary selector replay after A2 integration

Author evidence only. The actual integrated dependency is main
`1aecb789e298e4276db34a365a5c678b9045542d`; merge checkpoint
`a744f37bd3cc292ad818b0c86b8e8436e4daead9` resolves the evaluator's retained
TX metadata conflict by preserving main's positive TX selection and this PR's
last-success mixed-selector metadata. Both conflicting grouped test additions
are retained. No production CXX bridge remains. No new dependency is introduced
relative to that main endpoint; inherited main dependency changes are not new
PR choices.

## Fresh bounded experiment

`./verification/ordinary-selector-a2/reproduce.sh` compiles the included native
client from source and uses installed unmodified ModSecurity 3.0.17's public
API. The Rust grouped regression and native client consume the same physical
`rules.conf`. No historical artifact, native executable, suite input, traffic,
instrumentation, or intervention API is used. The three ordinary synthetic
transactions are completely specified in `native.cpp` and the selectable
`multi_match::safe_collection_order_composes_with_mixed_replay_and_later_tx_reads`
regression. Inputs cover duplicate/distinct header names, positive mixed named
query/method/missing-key candidates, duplicate form values plus method in phase
2, empty/nonmatching/absent values, and independent transaction reuse.

Fresh raw observations: `native.out`, `native.stderr`, `rust.out`, `rust.stderr`.
All **8 ordered SEM rows agree**: rule identity, message, logdata, counts, path,
retained name, capture, whole-TX readback and phase-2 readback. Native URI,
request-header and request-body returns are each 1. Rust additionally checks
Continue at every later phase, typed TX reads, capture and no extra messages.
SEM normalization only extracts explicit ordered rows; it does not compare
native diagnostic wording, matched offsets, audit serialization, every phase's
native return, or all log metadata. No full-compatibility or Safety conclusion.

Known versions: rustc/Cargo 1.100.1; rustfmt 1.12.0-nightly
(cb1dc3302d 2026-12-11); pkg-config and runtime ModSecurity 3.0.17. Appendix A
archive SHA-256 was verified as
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Inherited Cargo flags/configuration were used without overrides.

## Separate adjacent gap (not silently corrected)

The first fresh fixture additionally captured the header-name regex. It exposed
SELECTOR-A2-HEADER-CAPTURE-001: native retains `TX.1=Basket`, Rust retains
`Orchard`, although both retained header message values/names are Basket.
`header-capture.conf`, `header-capture.native.*`, and `header-capture.rust.*`
retain this input and the failed assertion. The isolated known-gap regression
asserts the native value and is explicitly ignored by default, not counted as
passing. Execute it with:

```
cargo test -p modsec --test chained_rules --locked header_name_capture_retains_last_native_candidate_known_gap -- --ignored --nocapture
```

A fresh detached worktree of main `1aecb789...` with only that self-contained
known-gap test and fixture also fails with the same Orchard/Basket observation
(`header-capture.main.*`), confirming this is already present on actual integrated
main rather than introduced by mixed replay. The first attempted baseline
command accidentally selected the ignored test in the primary directory; it
is not baseline evidence. The corrected command ran in the detached main
worktree and executed one failing test. This adjacent capture issue is not
fixed or represented as compatible. The passing overlap fixture differs only
by omitting capture on the header rule, with explicit empty-capture assertions;
all mixed/query/form capture assertions remain intact. This narrows the stated
new overlap scope, not existing PR coverage or assertions.

## Actual consumer overlap and retained scope

A2's safe `collection_order::indices` serves `variables::collection_indices`,
header projections, evaluator plural metadata, native-ordered matches/response
patterns/slash names, and audit header serialization. Mixed replay still
reverses physical occurrences *within each named query/form selector*, keeping
selector order and capture ownership. That is not replaced by whole-collection
A2 order. The real intersection is retained plural metadata, shared TX/captures
and subsequent rules; the new test composes header projection, mixed replay,
whole TX and form replay in one transaction. Original permanent multiple-key,
POST+method, name-pattern, chain-starter and mixed early-chain/whole-round
regressions remain intact, including the #7816349809 overlap requirement.

No chain, multiMatch, scalar TX/ByMsg, NAMES, host-override, syntax or header
behavior is intentionally broadened by the PR-specific production delta.
The inherited main implementations are retained. Existing original-counterexample
and author-comparison evidence remains historical endpoint evidence only; it is
not relabelled a new-head or independent measurement. This experiment does not
replay historical inputs or claim new measurements for them.

## Section 6.4 direct and indirect inventory

Relative to integrated main: no added/modified project unsafe function, unsafe
method, unsafe block or unsafe impl, and no new FFI boundary. The previous
`header_bridge::ffi::header_indices`, CXX generated boundary, native header
implementation and decoder are absent from the actual tree; the old CXX hold
is historical, not evidence against the replacement.

The changed evaluator's affected candidate replay, capture pairing, TX writes,
retained metadata and consumer functions above are safe Rust. The ordering
model and `variables`, `evaluate`, `state`, `fields` contain no unsafe objects.
Regex matching still uses the existing safe pcre2 crate interface; replay does
not add transformation/operator calls or change their ownership contracts.
No project unsafe object was identified as newly/indirectly affected by the
PR-specific delta after removal of CXX. Existing unrelated FFI is not claimed
tested, cleared or changed. Driver and independent reviewers must reassess this
inventory on the full published head; ordinary QA cannot substitute for any
applicable dedicated Safety report.

The additional grouped `argument_substring::substring_origin_delivery_composes_with_mixed_query_method_effects`
control permanently addresses the integrated #7816349809 match-metadata overlap.
It composes singleton Contains/origin delivery with multi-key/method replay in
three transactions (swapped occurrences and empty/missing inputs), checks exact
retained and callback references/transaction association, and ensures no origin
reason leaks to mixed or later messages. It checks typed count/path/capture,
last-success metadata and phase-2 reads. Targeted locked execution passed one
selected test. An initial test-only offset expectation used a three-byte GET
prefix; corrected references account for the actual four-byte method pear.
This is Rust functional QA, not a new native comparison or Safety evidence.
