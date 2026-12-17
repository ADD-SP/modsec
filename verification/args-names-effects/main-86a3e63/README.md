# Actual current-main integration: 86a3e631

Following merger HOLD #7818033939, Swarm merge_base imported actual main
86a3e63129e46c235c5cf6e72f3c9b55f145d0a3 onto ff6b97ae52a9116e12a7717d0a49e03b5290b1d5,
producing c8eba3180ce05b46f149088092cc77bccb3b2519. Common ancestor:
350a14e8916806d4bfc4034a814583e0ad2623c9. No textual conflict hunks,
hand-carried unrelated changes or manual resolution. Three-way inspection:

```sh
git diff 350a14e89 ff6b97ae -- crates/modsec/src
git diff 350a14e89 86a3e631 -- crates/modsec/src
git diff 86a3e631 c8eba318 -- crates/modsec/src
```

Main adds #1208 ordinary multipart filename/size metadata and #1209 standalone
positive scalar URI multiMatch rounds, including capture replacement, per-round
action execution, and final retained context. Those evaluator changes coexist
with A2's separate bare-name grouping and collection-order callers. The integrated
source preserves all actual main changes, including #1201/#1202, #1205/#1206,
and configured Unicode fallback. No new production rewrite was required.
T-2518 author agent-5993 was notified of the overlapping future positive TX
selector work; that separate unmerged work is not included or claimed fixed.

## Ordinary combined-consumer evidence

combined.conf extends the preceding main-350a14e fixture by a standalone URI
rule matching ordinary basket labels in two changed successful rounds. Messages
and phase return status match byte-for-byte: combined.native.out and
combined.rust.out (70 lines each). No normalization. These include repeated
fresh positive transactions and a fresh nonmatch, bare duplicate case/spelling
trace, mixed selectors, chain starter captures, empty interior retained slots,
whole TX final member/echo identity, standalone Medlar/medlar captures, and
phase-2 saved values. Native stderr includes original warnings and timestamps.
The grouped request_fields regression additionally interleaves the fresh
nonmatch between positives and asserts TX state. Its first run exposed a test
expectation mistake: the nonmatch still captures /grove through the earlier
URI starter. The corrected assertion preserves that existing behavior; no
production behavior or previous assertion was removed.

Reproduce with the SAME physical fixture and existing source-only clients:

```sh
D=verification/args-names-effects/main-86a3e63
I=verification/args-names-effects/integration
g++ -std=c++17 "$I/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-native-86a3e63
/tmp/t2393-native-86a3e63 "$D/combined.conf" > /tmp/combined.native.out
cp "$I/client.rs" crates/modsec/examples/t2393_combined_scratch.rs
cargo run -p modsec --locked --example t2393_combined_scratch -- "$D/combined.conf" > /tmp/combined.rust.out
rm crates/modsec/examples/t2393_combined_scratch.rs
cmp /tmp/combined.native.out /tmp/combined.rust.out
cargo test -p modsec --locked --test request_fields bare_name_integration
```

Observed production endpoint c8eba318; regression/documentation added afterward.
Versions and Appendix A archive hash are in environment.txt. The unchanged
public #1201 follow-up #7817296270 fixture and previous paired 14-line passing
outputs remain under main-350a14e/, with the earlier failing outputs under
latest-main/; neither is relabeled as a fresh measurement. This increment's
combined pair independently exercises whole-TX final identity. No new gap was
confirmed. No complete parity, randomized coverage, full error/audit serialization
or independent verification claim. Only isolated ordinary synthetic pass/log
public-API functional QA; no instrumentation, raw/unsafe/security tests,
intervention calls, external traffic, or real policy data.

## Bounds, provenance, and current affected §6.4 inventory

The unchanged A2 collection-order-model.md / .zh-CN.md describe clean-room
provenance, explicit portable GNU policy constants and supported-width fallback,
physical occurrence preservation, and non-quadratic ordering/storage invariants.
No copied GPL/GCC/libstdc++ code/table arrays or new dependency. Main's separate
bounded whole-TX policy/limitations are retained, not upgraded into an A2
large-collection complexity guarantee.

Direct new/modified unsafe objects: none. Removed CXX ordering bridge stays
removed. Rechecked indirect selector/transform/operator reachability inventories:
modsec::detector::detect_sqli, modsec::detector::detect_xss,
modsec::detector::modsec_detect_sqli, modsec::detector::modsec_detect_xss.
Changed scheduling/candidate selection can affect subjects reaching these
unchanged wrappers/declarations; source/contract stability does not exclude them.
No project-authored unsafe impl or further unsafe object was identified.
New exact-head independent per-object Safety remains required and must use
reproducible source bytes, addressing #7818033939 and source correction
#7818022718. Author ordinary tests are not Safety evidence or a substitute.
Build, targeted test, nightly fmt, and all-target Clippy results are separate.
