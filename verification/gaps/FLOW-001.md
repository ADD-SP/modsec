# FLOW-001: Missing `skipAfter` marker

- Category: semantic difference (startup-phase rule flow)
- Status: repaired in this unmerged branch; independent mainline recheck pending
- Scope: supported phase 1 only. The engine currently accepts/evaluates only phase 1; this observation makes no claim about other phases or cross-phase execution.
- Discovery SHA: `e7ac9f9e4dc31c29749549c18941265cf986b00a`
- Root cause: the Rust compiler rejected `skipAfter` unless a matching `SecMarker` existed. The reference accepts a missing marker. When a matching rule activates the directive, execution skips the rest of that phase; if its predicate is false, subsequent rules execute normally.
- Superseded evidence: the earlier local Rust assertion that `skipAfter:ABSENT` must fail load was invalid because it treated a positive `RulesSet::loadFromUri` rule count as rejection. On byte-identical `flow-001.rules`, original v3.0.17 returned `2`, meaning both rules loaded (the probe is detailed below). Preserve this explanation; the old expected rejection is not a compatibility oracle.
- Reference source: unmodified `/opt/modsecurity-3.0.17`, runtime pkg-config version `3.0.17`; source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
- Exact command: `g++ -std=c++17 verification/reference-regression/flow-001.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/flow-probe && /tmp/flow-probe`
- Raw reference output: `2` followed by newline. The C++ probe invokes `RulesSet::loadFromUri` against the exact fixture in this directory. Fixture SHA-256: `58b575b4c66fc52ffbcb63f28fd7c8fdb89b41d8479a688273b08c1f9e5049eb`.
- Distinguishing regression: `crates/modsec/tests/phase1.rs::skip_after_repeated_matches_and_missing_marker`; POST matches and skips the remaining rules (Continue); GET does not match skipAfter and is denied by following rule 85 (405).
- Fix: removed compile-time marker existence validation; runtime flow already skips remaining rules while active and clears at an encountered marker.
- Recheck: pending independent comparison on mainline after merge. The regression is permanent and local Rust test results are recorded by the implementing task; no official randomized/integration claim is made.
