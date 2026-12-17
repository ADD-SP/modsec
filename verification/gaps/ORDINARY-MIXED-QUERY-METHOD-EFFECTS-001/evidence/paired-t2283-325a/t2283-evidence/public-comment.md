Independent post-integration offline comparison, **not final acceptance**.

Actual product checkout and disposable source worktree both verified with `git rev-parse HEAD`: **b89c4ee1e33350d22af48f2ccbdb6458f06709fb**. This freshly measures the integrated version, not the earlier T2252 endpoint 8d0e9271e374a8bc76c38674e67a10915ab44c7e. This comment is associated with verified merged PR head **05dc833057451cb188f1df37ad76c50bcbadf6d0**.

I wrote and compiled new independent Rust/public-C++ consumers from source. Reference runtime and pkg-config report **3.0.17**, official tarball SHA256 matches Appendix A. Both consumers read **the same physical rule file and input TSV**, with identical method/URI/body/header bytes, fresh transactions in the same order, and five ordered phase calls. No traffic, intervention calls, instrumentation or product edits. Native `processURI(uri, method, "1.1")` ordering is independently checked: GET `/orchard?basket=Guava` logs both the known method and named-query control IDs on both clients. Native retained records are actually read from public `m_rulesMessages` via `rule_message.h`; Rust uses `tx.messages()`.

**Repaired ordinary GET pair:** 4 new configurations (both selector orders, capture on/off), 10 ordered transactions each, **200/200 cumulative phase snapshots identical** including IDs, msg/logdata, counter/path/capture witnesses and later-phase readback. New fruit labels Guava/Lychee exercise repeated values, mixed successes/misses, method-only/query-only positives, all misses, and a final miss after positives. Exact public 225300–225302 fixture plus expanded public-test reconstruction: **100/100 identical snapshots**. Known-answer controls: **50/50 identical**. In this finite scope I found no counterexample to #1090's stated GET metadata repair.

**Separate, actionable residuals — not attributed as regressions from #1090:**

1. **Third-selector / original-query versus added URI key.** Shared minimized configuration:
```apache
SecRuleEngine On
SecAction "id:227940,phase:1,pass,nolog,setvar:tx.n=0"
SecRule ARGS_GET:basket|REQUEST_METHOD|ARGS_GET:extra "@rx ^(Guava|Lychee)$" "id:227941,phase:1,pass,log,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n}'"
```
Request method `Guava`, URI `/orchard?basket=Lychee`, body `seed=Stone`: native actual ID **227941**, msg `fruit=Guava;name=REQUEST_METHOD`, data `n=2`; Rust same ID, msg `fruit=Lychee;name=ARGS_GET:basket`, data `n=1`. Add `&extra=Guava`: native msg becomes `fruit=Guava;name=ARGS_GET:extra`, data `n=3`; Rust stays Lychee/ARGS_GET:basket, n=1. Negative control agrees with no message. Thus the absent third key already distinguishes this broader selector class; adding a matching URI key changes the native result further. This is **not** a failure of the repaired two-selector class. Host-injected argument APIs were not tested.

2. **Adjacent ordinary POST phase-2 effects.** Shared minimized configuration:
```apache
SecRuleEngine On
SecRequestBodyAccess On
SecAction "id:227940,phase:1,pass,nolog,setvar:tx.n=0"
SecRule ARGS_POST:basket|REQUEST_METHOD "@rx ^(Guava|Lychee)$" "id:227941,phase:2,pass,log,setvar:tx.n=+1,msg:'fruit=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME}',logdata:'n=%{tx.n}'"
```
`POST /orchard`, form body `basket=Guava&basket=Lychee`: native ID **227941**, msg `fruit=Guava;name=ARGS_POST:basket`, data **n=2**; Rust same ID and msg, data **n=1**. Body `basket=Stone` misses on both. Four expanded POST configurations each have 24/50 differing snapshots. This records #1083-adjacent coexistence limitations, **not a causal claim about #1083** without historical execution.

All 14 configurations including minimized controls: **625 snapshots, 495 equal / 130 different**; snapshots repeat retained messages and are not independent randomized-case counts. Mixed multiMatch remains separate and **unmeasured**, not a pass.

**Evidence and reproduction:** saved both complete final source programs (`paired.rs`, `native.cpp`), all shared physical fixtures/TSVs, hashes/inode manifest, full raw outputs, normalized paired observations, version/build receipts, targeted-test log and detailed English report in durable artifact **90cabeb5-2f67-4446-bff7-81c641f6db2a**, SHA256 **a5a63f59517c5af4a370ffe68b248bb4722d0eae1b0738f6798df5de5fc50612**. No executable binaries included. Compile C++ with `c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native`; place the Rust source temporarily under `crates/modsec/examples/t2279_paired.rs`, then run `cargo run --locked -p modsec --example t2279_paired -- SHARED_CONF SHARED_TSV`. Both programs take those same two file paths. Full isolated checkout/reproduction commands are retained in REPORT.md.

**Checks tracked separately:** fresh source Rust dev build succeeded with normal locked Cargo resolution; native source compilation succeeded; every actual fixture invocation exited 0. Initial build invocation intentionally had a nonexistent fixture and returned an I/O error after successful compilation; not counted as a comparison. `cargo test --locked -p modsec --test multi_match` on the verified integrated SHA: **20 passed, 0 filtered**. No Clippy/fmt/workspace/coverage run in this evidence-only assignment.

**Observation limits:** all Rust phase calls actually returned Continue; native initialization/load/phase integer returns are preserved as diagnostics, not inferred HTTP/intervention status. Effects and native captures are witnessed through actual rule logdata, not private collection inspection. Rust phase/rule observer diagnostics are preserved (#1080 coexistence only; no native observer-equivalence claim). Response status 200 with text/plain header and empty body, fixed request headers, no rules using connection metadata; native connection initialization has no corresponding Rust field in this client. No audit-file/status conformance, chain, multiMatch, full official corpus or acceptance claim. No production linkage to libmodsecurity was introduced.

<!-- kon-swarm:953efe38b344c54ce672162330975c75594ad6f900e365897e4eac4f59d3a6da -->
