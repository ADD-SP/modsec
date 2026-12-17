# Ordinary request-header-name pattern: full dictionary context

Task T-2598; public #1239 comment 7823180252. Baseline:
6e371ff253010e67ac61b2b23f8cb6279dc41599. Reference: unmodified 3.0.17,
public in-memory APIs; version/archive receipts in version.txt.

## Reproduction and observations

Run from the repository root:
`sh verification/header-name-final/reproduce.sh /tmp/header-name-final-check`.

The fresh native.cpp and header_name_final Rust example load each complete
configuration once and reuse it for 15 labelled, isolated POST /greenhouse
transactions with empty bodies. All five phase returns are checked; native
intervention is absent and Rust returns Continue. D is observer/callback delivery,
R is the retained record; order and data bytes are compared separately.
final.conf has no TX replay. replay.conf adds two adjacent ordinary TX writes;
the second reads the accumulated first write. A later rule reads both captures
and accumulated values. Neither identical retained messages nor replay alone
is treated as proof of final capture state. The grouped regression additionally
checks direct Rust TX readback, separately from delivery and retained records.

before-inputs.tsv has the seven-row reduction initially measured through the
existing header_garden/native public clients (GET /garden, no body). before.native,
before.rust and replay.before.rust preserve those raw baseline observations;
replay.native is the fresh expanded POST reference stream, not the seven-row
baseline. The first two baseline rows reproduce the distinct context:
Content-Type plus moss_rose:leaf, fern_iris:seed => native moss/rose,
Rust fern/iris. Reversal agrees; repeated moss differs again. Empty, singleton
and nonmatch controls agree. Removing Content-Type removes the two-name
difference. The new POST clients confirm the corrected result with the same
labels and reference behavior.

final.native/final.rust and replay.native/replay.rust are the expanded fresh
observations: both configurations agree on all 15 rows (30 directed pairs,
not randomized counts). They include reversal, interleaved repeats, multiple
captured pairs, singleton, no match, reset, extra unselected names and a
larger dictionary crossing its first growth boundary. Bare/literal/value/
response and form controls remain in the pre-existing selected regressions.

## Root and bounded repair

The evaluator reconstructed dictionary order from successful, family-prefixed
matched names. Native AnchoredSetVariable::resolveRegularExpression in released
src/anchored_set_variable.cc traverses the complete dictionary before filtering,
inserting each selected value at the front. An unselected Content-Type changes
bucket topology, so rebuilding only successful names is not equivalent.
The Rust collection policy was already safe Rust; it is unchanged.

Only ordinary positive single REQUEST_HEADERS_NAMES static-pattern selectors
now project the full physical request-header dictionary, then map selected
occurrences back to their paired contexts/captures. Both the singular final
context and adjacent TX replay use those indices. Repeated physical names have
identical name-operator inputs; indices are consumed once. No generic variable,
shared collection, form, TX-union, chain or multiMatch changes. No dependencies,
unsafe bodies/contracts or public APIs change. Indirectly, changed TX producer
values may reach the existing detector wrappers/declarations and C bridge:
Driver notified for independent exact-head §6.4 handling; no Safety substitution.

An initial error-test assumption that a malformed selector was rejected proved
incorrect; no product behavior was changed for that unrelated assumption.
The scoped error control instead asserts malformed capture-operator rejection.
The normal/boundary regression passed before that test-only correction.

Limits: finite harmless garden labels only; no official suites, security tests,
detector execution, external traffic, raw calls or instrumentation. Audit-file
and debug-prose parity, arbitrary transformations, other dictionary policies
and excluded/updated/dynamic selectors are not established. Existing #1239
replay and #1243 form controls are preserved, not claimed newly implemented.
