## Independent fixed-main comparison after #1033 (T-2116)

**The measured negative-chain multiplicity correction is confirmed within this bounded study; positive chain neighbors agree. Separate nonchain multiMatch differences remain. Not final acceptance.**

Actual primary and executing scratch `git rev-parse HEAD` both returned **2fc5c691b0d437336dee5658642154927083d941**. Verified merged PR head **cc45f2513e47f768a1c1e3836935f21f9cbe6fbc** is an ancestor. This is integrated-main evidence, not a test of the historical PR checkout or reuse of T2102's b23289e6502afcd9ecd9aa56220e2dfe5964bd8d results.

I located the new chained_rules negative regression and checked-in native example, then independently wrote, compiled and executed new Rust and C++ source consumers against the product and installed unmodified public v3.0.17. Both read the **same physical rule files and ordered inputs**, not separately generated configurations. Native uses processURI(uri,"GET","1.1"). GET, HTTP1.1, empty request/response headers/bodies, connection, response200 and ordered connection → request headers/body → response headers/body → logging calls match.

### Newly executed results
**13 configurations ×31 ordered fresh transactions =403 paired groups:395 exact ordered-message agreements;8 differences confined to nonchain multiMatch. All372 chain groups agree**, including exact original public rule bytes. Missing/negative controls are not claimed as successful chain matches.

- **Original #1023 comment7792613939 counterexample:** exact archived public_negative.conf bytes, duplicate skip URI: BOTH actually emit ID210201 once, witness210202 **hits2/children1**, retained at210203. The prior negative-chain native2/Rust1 discrepancy is not present here.
- **Independent ordinary labels beyond the author's inputs:** rambutan/durian/persimmon/dragonfruit (verified absent from archived author inputs). Negative parent/middle and renamed orchard target cover mixed/all/absent/empty, repetition, candidate order, success and late miss, and request/response access On/Off variants.
- For `fruit=rambutan&fruit=dragonfruit&fruit=persimmon&fruit=persimmon&gate=open`, both observe ID211602 **hits3/children1**, labels `seed>persimmon>persimmon>rambutan`, previous `seed>persimmon>persimmon`, and pairs `start[seed/persimmon][seed>persimmon/persimmon][seed>persimmon>persimmon/rambutan]`. Open gate emits chain211601/finished1; closed gate suppresses chain211601 but keeps prior effects/children1/finished0. Phase2 witness211603 agrees. All-underlying-match and absent controls keep hits0/children0; later fresh transactions reset state.
- **Positive regex chain neighbors:** rambutan,durian gives BOTH hits2/children1, labels `seed>durian>rambutan`, pairs `start[seed/durian][seed>durian/rambutan]`, final capture rambutan AND sequential capture RHS accumulation **`initial>durian>rambutan`**. Late miss retains these values, finished0, no chain message. Reverse order and equal repeated candidates agree. This checks capture-dependent TX expansion, not just final capture.
- Known-answer controls actually observe211690 only for /known-answer (not /other), and211691 for response200 on both clients. Native phase returns were1, Rust Continue; these integers alone were NOT used as match evidence.

### Separate actionable residual (not attributed to this PR)
**Nonchain multiMatch:8/31 different rows**, extending the already separate public7792613939 residual with new concrete labels. For rambutan,durian, native emits TWO211601 records (first hits1/label durian/capture durian, then hits2/labels durian>rambutan/capture rambutan). Rust emits ONE211601 (hits2/labels rambutan>durian/capture rambutan). Independent witness logs also differ in ordered assignments/capture-RHS accumulation; equal final capture masks the difference. Equal repeated labels still differ in message count. Keep this separate from the confirmed negative-chain correction and other negation-truth gaps; no shared root cause/regression attribution inferred.

### Evidence and reproduction
Final immutable artifact **5170aae2-2f07-44ae-9253-1df6178da2cb**, `T2116-independent-1033-final-evidence.tar.gz`, SHA256 **8abc28cdc0e977c9b254ac48524aef76bf682a44f639201402f5300b7f9e6a1d**, also saved locally at /tmp/T2116-final-evidence.tar.gz. It retains BOTH final executable source files, all13 shared rule files, ordered inputs, hashes/physical stats, raw stdout/stderr, paired.json, comparator, build/test logs, versions/lock hash and REPORT.md with isolated clean reproduction commands. No binary included; no archived script/binary executed. Original public fixture hash:3eccf69896767e01a6abb56085c32a42d22f40e4bfec53ae77531842ed34e876.

Separate checks on this fixed endpoint, normal locked Cargo (not offline), RUSTFLAGS=-D warnings:
- Native g++ -std=c++17 -Wall -Wextra + pkg-config modsecurity: build and run pass.
- cargo build/run --locked -p modsec --example probe1033: pass.
- cargo test --locked -p modsec --test chained_rules query_candidate_effects: **3 passed**,33 filtered; includes the new negative regression.
- cargo test --locked -p modsec --test phase1: **98 passed**.
- Clippy, formatting and full workspace tests: **not run**, not implied by prior passes.

Runtime/pkg-config identify3.0.17; installed library /usr/local/lib/libmodsecurity.so.3; supplied release archive matches mission SHA256. Native library supplied prebuilt, not independently rebuilt; optional build flags not exhaustively reconstructed. Native direct TX storage was not read: observable TX evidence is expanded public rule logs. Captures under negated regex, other selectors/operators, arbitrary transforms, audit metadata/error wording, persistence, concurrency and whole-engine compatibility remain untested. No product edits, intervention API, instrumentation, live traffic, real corpus or security testing. Internal execution equivalence is not claimed.

<!-- kon-swarm:d70e552491ab4fab0e62513c09084645f880a64d78551ce17672dd16bab22047 -->
