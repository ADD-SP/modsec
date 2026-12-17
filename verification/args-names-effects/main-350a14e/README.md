# Actual main integration after the merger HOLD

Swarm `merge_base` imported actual main `350a14e8916806d4bfc4034a814583e0ad2623c9`
onto PR #1154 head `de5e0aa33099d5234dc50c63585c7e5d6e5488c2`, producing
`4c5ee07eca30a91ff0637974763755047eaf7cf0`. The common ancestor is recorded
in environment.txt. There were zero textual conflict hunks; no manual resolution,
cherry-picking, or hand-carrying of unrelated hunks. Inspect the three-way deltas:

```sh
git diff e9ec6c860894045d3c6b35faa2c56e82604de12c de5e0aa -- crates/modsec/src
git diff e9ec6c860894045d3c6b35faa2c56e82604de12c 350a14e -- crates/modsec/src
git diff 350a14e 4c5ee07 -- crates/modsec/src
```

The second delta adds whole-TX creation/bucket-group identity (#1206), interior
named-query multiMatch commits (#1205), metadata/default-action reconciliation
(#1178), and quoted logdata loading. Earlier #1201 retained final whole-TX
metadata, #1202 scalar URI starter slots and configured Unicode scalar fallback
are retained. The actual cumulative evaluator has all of these plus A2 safe
collection order and physical bare-name replay. No new production edit beyond
the main merge was needed. Agent-5960 confirmed #1206 is delivered and owns the
public whole-TX follow-up; no competing fix was made here.

## Ordinary public-API evidence

The prior combined fixture was rerun unchanged: combined.native.out and
combined.rust.out match byte-for-byte (40 lines). The public #1201 follow-up
#7817296270 was rerun from the already preserved exact fenced rules and specified
POST/GET/POST inputs: public.native.out and public.rust.out now match (14 lines).
POST retains `TX:mango|kiwi` and the following `TX:echo|kiwi`; GET has no messages.
The older failing outputs under latest-main/ remain unchanged as BEFORE evidence,
not relabeled as passing. The complete seven public discussion items were read
again to exhaustion. No private historical bytes are claimed.

New combined.conf appends ordinary interior query rounds and a distinct whole-TX
pair/echo witness to the existing mixed/bare/scalar-starter fixture. Both fresh
positive transactions and the intervening fresh nonmatching transaction are
covered by the permanent grouped request_fields regression. Interior successes
retain two empty parent slots before the final `2|yes` message; later pair and
echo messages retain `TX:mango|kiwi` / `TX:echo|kiwi`. Duplicate physical names,
case/spelling, earlier bare setvar trace, phase-2 logdata and closed scalar gate
remain intact. interior.native.out and interior.rust.out match byte-for-byte
(60 lines), no normalization. Native stderr is preserved, including its callback
warning/timestamps; full error/audit serialization is not claimed.

Reproduce using the same physical fixtures and existing source-only clients:

```sh
D=verification/args-names-effects/main-350a14e
I=verification/args-names-effects/integration
L=verification/args-names-effects/latest-main
g++ -std=c++17 "$I/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-combined-native
/tmp/t2393-combined-native "$D/combined.conf" > /tmp/interior.native.out
cp "$I/client.rs" crates/modsec/examples/t2393_combined_scratch.rs
cargo run -p modsec --locked --example t2393_combined_scratch -- "$D/combined.conf" > /tmp/interior.rust.out
rm crates/modsec/examples/t2393_combined_scratch.rs
cmp /tmp/interior.native.out /tmp/interior.rust.out
# Use $L/combined.conf instead for combined.* outputs.
g++ -std=c++17 "$L/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-public-native
/tmp/t2393-public-native "$L/public-7817296270.conf" > /tmp/public.native.out
cp "$L/client.rs" crates/modsec/examples/t2393_public_scratch.rs
cargo run -p modsec --locked --example t2393_public_scratch -- "$L/public-7817296270.conf" > /tmp/public.rust.out
rm crates/modsec/examples/t2393_public_scratch.rs
cmp /tmp/public.native.out /tmp/public.rust.out
cargo test -p modsec --locked --test request_fields bare_name_integration
```

Observed production endpoint: 4c5ee07 (new regression added afterward).
Unmodified Appendix A archive digest, runtime pkg-config version and compilers
are in environment.txt. This is author-side finite benign functional QA, not
independent review, Safety, suite execution, random testing or complete parity.
No instrumentation, intervention calls, unsafe/raw tests, security probing,
external traffic or real policy inputs. Build/test/fmt/Clippy evidence is separate.

## Bounds, provenance and §6.4

A2 collection_order.rs and its documented GNU constants, checked supported-width
fallback, ASCII-folded byte identity, linked invariants, non-quadratic map/rehash
bounds and clean-room provenance are unchanged. No copied GPL/GCC/libstdc++
implementation or table arrays, dependency changes or new FFI. Main's independent
whole-TX state metadata uses a bounded-reference 1031-bucket policy and vector
insertion; its larger-collection complexity/rehash limitations are not an A2
complexity guarantee or a new claim of whole-TX completeness. This increment
preserves that main behavior without an unrelated rewrite.

Direct unsafe additions/modifications: none; removed header CXX bridge stays
removed. Indirect impacted objects remain `modsec::detector::detect_sqli`,
`modsec::detector::detect_xss`, `modsec::detector::modsec_detect_sqli`, and
`modsec::detector::modsec_detect_xss`. Shared selector/transform/action paths can
reach all four; unchanged source/contracts do not exclude them. No unsafe impl
or other project-authored unsafe object was identified. New exact-head independent
per-object Safety is required, and the Driver was alerted. Author-side tests do
not exercise detectors and do not substitute for that gate.
