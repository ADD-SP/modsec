# Actual main f23f562 integration

Swarm merge_base imported f23f5629d24da2a282ec54f8665e2473288406a8 onto
266fa209b010ed20d870fa5949952c663b30ab28, yielding
768130014f4e1d609b4c934e23352211c00f645a. Common ancestor:
86a3e63129e46c235c5cf6e72f3c9b55f145d0a3. No textual conflicts, manual
resolutions or hand-carried unrelated hunks. Three-way inspection commands:

    git diff 86a3e631 266fa209 -- crates/modsec/src
    git diff 86a3e631 f23f5629 -- crates/modsec/src
    git diff f23f5629 768130014 -- crates/modsec/src

Actual main adds #1210 terminal bare numeric metadata loader behavior,
#1167 empty negated TX regex selection, and #1194 plural-selector identity.
All were preserved, along with prior #1201/#1202, URI round scheduling and
Unicode fallback. No production changes were needed. Prior A2 clean-room
provenance, portable constants/width fallback, physical occurrence semantics
and non-quadratic order-model invariants remain unchanged.

## Ordinary combined-consumer evidence and permanent regression

combined.conf extends main-86a3e63/combined.conf with a plural chain retaining
MATCHED_VARS:ARGS_GET:basket, an absent TX regex negative selector, later
phase-2 TX readback, and a terminal bare accuracy operand owning its nolog suffix
and a later declaration. Earlier mixed/starter/whole-TX/retained-slot behavior
is still asserted. The grouped request_fields regression alternates fresh
positive/nonmatch/positive transactions and checks trace spelling, TX values,
ordered message IDs, metadata, plural identity and absence of swallowed actions.

Both clients use the SAME physical rule file and unchanged public APIs.
Native stdout and Rust stdout match byte-for-byte. No normalization.
The first fixture draft used a standalone plural rule, which correctly saw no
retained entry; it was changed to the ordinary chain shape already documented
in #1194. There was no observed engine mismatch or new confirmed Gap.
Versions/archive hash are in environment.txt; native.stderr retains original
warnings and timestamps. Production endpoint measured: 768130014; only fixture,
regression and documentation additions followed.

    D=verification/args-names-effects/main-f23f562
    I=verification/args-names-effects/integration
    g++ -std=c++17 "$I/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2393-native-f23
    /tmp/t2393-native-f23 "$D/combined.conf" > /tmp/native.out 2> /tmp/native.stderr
    cp "$I/client.rs" crates/modsec/examples/t2393_combined_scratch.rs
    cargo run -p modsec --locked --example t2393_combined_scratch -- "$D/combined.conf" > /tmp/rust.out
    rm crates/modsec/examples/t2393_combined_scratch.rs
    cmp /tmp/native.out /tmp/rust.out
    cargo test -p modsec --locked --test request_fields bare_name_integration

Earlier public follow-up #7817296270 evidence and §5.5 provenance remain under
main-350a14e/ and latest-main/, not relabeled as new measurements. This is finite
ordinary synthetic pass/log compatibility QA, not broad parity or independent
verification. No raw/unsafe/security tests, instrumentation, intervention calls,
real policies or external traffic. No new dependency or copied GPL/GCC/libstdc++
code/table arrays. Build, tests, nightly formatting and Clippy are recorded
separately on the published exact head.

## Recomputed §6.4 inventory

Direct added/modified unsafe objects: none; the removed CXX ordering bridge
remains removed. Indirectly affected unchanged objects, including detector
consumers of selected/transformed subjects:

- modsec::detector::detect_sqli
- modsec::detector::detect_xss
- modsec::detector::modsec_detect_sqli
- modsec::detector::modsec_detect_xss

No further project-authored unsafe object or unsafe impl was identified in this
increment. Subject selection/scheduling and loading affect reachability despite
unchanged contracts. New exact-head per-object independent Safety is required;
older reports and ordinary author tests do not substitute. Driver was notified.
