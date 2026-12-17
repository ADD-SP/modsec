# Actual latest-main integration (2026-12-17)

Author-side finite ordinary functional QA, not independent review or Safety.
Swarm `merge_base` integrated actual main `e9ec6c860894045d3c6b35faa2c56e82604de12c`
into PR head `07f66e891fedcf883b9438284e8ec2a9dde4b9ce`, creating
`5482efbc51a889726a2ca1fa6da8cf18e337f2f6`. Three-way common ancestor:
`cf2d72fee038c890248eb7a83ab5e509c3816959`. There were **zero textual conflict
hunks**; no manual resolution or hand-carried unrelated hunks. Compared both
fork-to-endpoint deltas: main adds scalar URI starter commits, standalone whole-TX
retained metadata, Unicode fallback, setvar parsing and host debug observations.
The PR adds A2 safe collection order and bare-name grouped replay. These shared
consumers require semantic checks despite clean textual integration. Production
changes in this increment are solely the actual main merge; A2 policy, explicit
GNU constants, supported-width fallback, provenance and bounds are unchanged.
See `collection-order-model.md`; no GPL/GCC implementation or table arrays copied.

## Combined consumer evidence

`combined.conf` extends the retained integration fruit fixture with scalar URI
multiMatch starter effects and a later TX witness. Existing `integration/client.rs`
and `integration/native.cpp` load the **same physical file**, execute the same two
positive queries then a fresh closed-gate query, and print cumulative phase-1/2
records. On the merged production checkpoint above, stdout matches byte-for-byte
(40 lines), without normalization: duplicate/case-preserving bare action trace,
mixed method/query, whole-TX, keyed and scalar URI starter slots, retained message
logdata and later effects coexist. The closed gate preserves one scalar starter
success but no child effect. Permanent tests remain grouped in `request_fields`.
This is not broad whole-TX, arbitrary chain, log serialization or native parity.

```sh
D=verification/args-names-effects/latest-main
I=verification/args-names-effects/integration
g++ -std=c++17 "$I/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-combined-native
/tmp/t2393-combined-native "$D/combined.conf" > "$D/combined.native.out" 2> "$D/combined.native.stderr"
cp "$I/client.rs" crates/modsec/examples/t2393_combined_scratch.rs
cargo run -p modsec --locked --example t2393_combined_scratch -- "$D/combined.conf" > "$D/combined.rust.out" 2> "$D/combined.rust.stderr"
rm crates/modsec/examples/t2393_combined_scratch.rs
cmp "$D/combined.native.out" "$D/combined.rust.out"
cargo test -p modsec --locked --test request_fields bare_name_integration
```

## Preserved public follow-up, not fixed here

Read all seven public #1201 discussion items to exhaustion. `public-comment.txt`
preserves #7817296270; `public-7817296270.conf` equals its complete `apache` fenced
bytes (SHA-256 `ec30c543cac94a8c30e4435ab5d2702b543bbb667c18a5a65b71e9aec7d1fc30`).
Input is the publicly specified POST/GET/POST `/fruit`, fresh transactions, no body
or headers. Our clients additionally call phase 2 and preserve cumulative records;
the original discrepancy is already visible at phase 1. No historical private
file bytes or artifact continuity is claimed. Reproduced on the same production
checkpoint: Rust POST emits 249612 `TX:plum|guava`; native emits 249612
`TX:mango|kiwi` and 249613 `TX:echo|kiwi`. GET has no messages on either side.
Raw `.out` and `.stderr` preserve the discrepancy, not a compatibility pass.
T-2507 / PR #1206 owns the separately coordinated fix (agent-5960); no competing
whole-TX edit is included here. This result supplements §5.5 T2492-001 and must not
be erased or relabeled as fixed by the main merge. Prior whole-TX four regressions
still pass. New head integration with #1206 requires impact reassessment.

```sh
D=verification/args-names-effects/latest-main
g++ -std=c++17 "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-public-native
/tmp/t2393-public-native "$D/public-7817296270.conf" > "$D/public.native.out" 2> "$D/public.native.stderr"
cp "$D/client.rs" crates/modsec/examples/t2393_public_scratch.rs
cargo run -p modsec --locked --example t2393_public_scratch -- "$D/public-7817296270.conf" > "$D/public.rust.out" 2> "$D/public.rust.stderr"
rm crates/modsec/examples/t2393_public_scratch.rs
# Expected nonzero until the separate whole-TX fix is integrated:
diff -u "$D/public.native.out" "$D/public.rust.out"
```

`environment.txt` records versions, reference archive digest and endpoint.
Unmodified Appendix A 3.0.17 only, source-only clients built here, public safe
interfaces, ordinary synthetic pass/log fruit data; no instrumentation,
intervention calls, suites, external traffic, raw/unsafe or security testing.
Native stderr retains its original diagnostic IDs/timestamps; no error/audit
log completeness is asserted. Checks/build/fmt/Clippy are separate PR evidence.

## Recomputed §6.4 inventory

Direct unsafe additions/modifications: none. Removed CXX header bridge remains
absent. Search of project Rust sources still locates unsafe only in `detector.rs`.
Indirect candidate/subject consumers remain all four objects:
`modsec::detector::detect_sqli`, `modsec::detector::detect_xss`,
`modsec::detector::modsec_detect_sqli`, `modsec::detector::modsec_detect_xss`.
Shared A2 ordering reaches selector dispatch even though native contracts and
pointer lifetimes are unchanged. No unsafe impl. No new unsafe object from main's
safe starter, TX, fallback or debug work was identified. Changed reachability is
not excluded because code is unchanged. Driver notified: new exact-head independent
per-object Safety is a gate, not replaced by these functional checks or old reports.
