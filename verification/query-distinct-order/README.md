# Bare ARGS_GET dictionary order (T-2627)

## Scope and design

Public #1258 comment 7825042065 retained a one-rule reduction at integrated
0716afcbc3dc5cb1936efbfbb19b07579fb02b2f. This task starts at
42cb23b53892ca5715734881baa3b9bfd7291e75. The ordinary three-name query
`Mint=marigold&Yarrow=clover&Zinnia=violet` selects Yarrow/clover in native,
but Zinnia/violet in the baseline. Both captures agree with their respective
winner; this is not the separately assigned bare ARGS stale-capture defect.
Removing either Yarrow or Zinnia makes that reduction agree.

Released source explains the difference: AnchoredSetVariable reserves ten
entries in an ASCII-insensitive unordered_multimap; bare resolve prepends each
iteration entry. Distinct-name order therefore is not first encounter order.
The existing independent safe Rust collection_order policy already models the
selected GNU libstdc++ 14.2 / 64-bit layout. Reuse it on complete **raw query
names**, including nonmatching neighbors, before operator filtering. Never hash
ARGS_GET-prefixed labels, rebuild the dictionary from matches, reverse all
candidates, or select a fixed ordinal. Per-name occurrence queues assign ranks
without using value equality; captures, values and physical key spelling stay
paired. Repeated equal values remain separate. Storage and host argument
readback stay physical. No new dependency, FFI, unsafe, or native linkage.

Only bare ARGS_GET evaluation changes. Bare ARGS, keyed/pattern routes,
name collections, count resolution and capture scheduling are untouched.
Existing capture/replay now receives the corrected sequence, so TX effects,
counts, scalar metadata, current capture and later readback agree together.
The production helper is shared across bare ARGS_GET evaluation contexts;
these finite examples do not establish every chain/union/multiMatch behavior.

## Paired evidence

`reduction.conf` and `effects.conf` each use the 26 transactions in inputs.txt.
The first is the reduced rule; the second adds per-candidate saved capture,
count and full labelled path, phase-1 and phase-2 readback. Both use fresh
transactions in one reused ruleset. Raw native output is retained verbatim;
permanent public-API tests print raw Rust output and compare without label or
other normalization, then separately assert Rust host TX readback.

Cases: six fresh permutations; zero/one/two names; repeated/equal/case-varied
names; unrelated prefix/suffix; nonmatching/empty values; and 10,11,12,22,23,24,
25 ordinary garden names around the first two dictionary growth boundaries.
Names were selected as ordinary garden vocabulary, never searched by hash or
bucket. No targeted collision construction, instrumentation or security test.
The original reduction was already independently confirmed publicly; the fresh
matrix includes it as an anchor (one duplicated native confirmation), not a
new independent result. Remaining permutation/count/effect cases expand scope.

Baseline production source with the new tests: 2 paired tests fail, malformed
rule rejection passes. Candidate: all 3 pass. The first attempted candidate
run exposed a client assertion error: SecAction without msg did not emit the
assumed readback record. Added ordinary msg:harvest to both readback actions,
regenerated that configuration's native output, and reran successfully. No
product behavior or assertion was weakened. Baseline and candidate transcripts
are separate immutable artifacts referenced by the PR.

## Reproduction and provenance

Reference archive SHA256:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
pkg-config and runtime identify unmodified ModSecurity 3.0.17 (Linux).
C++ compiler: Debian 14.2.0-19; selected libstdc++ 14.2 64-bit policy.
Rust/Cargo 1.100.1, inherited Cargo settings unchanged.

```sh
c++ -std=c++17 verification/query-distinct-order/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/query-distinct-native
/tmp/query-distinct-native --version
/tmp/query-distinct-native verification/query-distinct-order/reduction.conf \
  verification/query-distinct-order/inputs.txt
/tmp/query-distinct-native verification/query-distinct-order/effects.conf \
  verification/query-distinct-order/inputs.txt
cargo test --locked -p modsec --test ordinary_macro_setvars query_distinct_order:: -- --nocapture
```

Offline public APIs, valid in-memory requests, standard Host header, ordinary
pass/log only. No external traffic, full response/audit claim, official suite,
unfiltered lib/workspace execution, detector execution, hidden materials or
universal compatibility claim. Indirect changed TX operands can reach existing
unsafe consumers in other rulesets; dedicated current-head §6.4 evidence is
separate and required, not replaced by these functional tests. Gap remains
pending independent integrated confirmation.
