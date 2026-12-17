# T2368 independent integrated comparison of #1115

## Provenance and method

This is independent FAST §5.1 integration evidence, not final acceptance or a retrospective merge approval. Actual primary checkout, executing scratch checkout and second detached reproduction checkout each printed **4da8bc73224c06ff8c5054c0e67f13f0e100fe7b**. Separately, `read_pr(1115)` confirmed merged PR head **c85f33f79b7769ce1037a3645fce6f2bdec43a45**, task T-2313. Results apply to the fixed integrated main, not an execution of the PR branch. No product changes or dependency changes.

I located this PR's additions in `target_update::message_target_update_rejects_malformed_and_unsupported_forms_structurally` and `configuration_loading/load_error_ranges::included_single_quoted_bymsg_target_error_maps_to_child_line_in_order`, plus checked-in `verification/bare-id-target/native.cpp`. I also located the public upstream `examples/reading_logs_via_rule_message/simple_request.cc`. I independently wrote and compiled new paired consumers, not archived binaries or imported generic templates. Public #1091 comment 7802410229 was read in full and retained with SHA256 8ee7b8f8fbaedaacdd6b7e77096228fd52d61d0e374b0cd68d8b7b1712f40b00. Its earlier results are not counted here. New labels, IDs, values and inputs differ from the author tests; these are new synthetic equivalents, not assertions of historical fixture identity.

Each configuration is ONE physical file in `/tmp/probe2368/fixtures`. Both programs read exactly that same absolute pathname, including the same included child. `inputs.tsv` is likewise shared. File hashes, sizes, device/inode identifiers are saved. Each process creates a fresh engine and ruleset per configuration, then four ordered fresh transactions sharing the ruleset: added-hit, added-miss, added-hit-again, wrong-key. No connection phase on either side. Both receive GET HTTP/1.1, Host orchard.invalid, X-Seed plum, empty request body, response 200 HTTP/1.1 with Content-Type text/plain and empty body. Native calls `processURI(uri,"GET","1.1")`; actual method/URI known-answer rules 863100/863101 confirm argument order. Phases request headers/body, response headers/body and logging run in that order. Rust attaches borrowed request/response data at construction; native response preparation is immediately before phase 3. No intervention API is called.

Both consumers record cumulative ordered public rule messages at every phase: ID, message, logdata, ordered tags. Native uses installed public `rule_message.h` and `m_rulesMessages`; Rust uses `messages()`. Later phase-2 rule 863103 observes TX.harvest through actual logdata `seen`; no private collection inspection or inferred native values. Native phase return 1 and Rust `Ok(Continue)` are retained as distinct API-specific returns, not interpreted as intervention statuses. Response 200 is supplied input, NOT an observed enforcement outcome.

## New discriminating fixture

All ordinary configurations share these rules (only selector/update controls and the explicitly named original-hit/literal variants differ):

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:863100,phase:1,pass,log,msg:'method-is-GET'"
SecRule REQUEST_URI "@beginsWith /orchard" "id:863101,phase:1,pass,log,msg:'uri-is-orchard'"
SecRule REQUEST_HEADERS:X-Seed "@streq damson" "id:863102,phase:1,pass,log,msg:'DaMsOn',tag:'harvest',logdata:'label-retained',setvar:tx.harvest=seen"
SecRule TX:harvest "@streq seen" "id:863103,phase:2,pass,log,msg:'readback',logdata:'%{TX.harvest}'"
SecRuleUpdateTargetByMsg DaMsOn ARGS_GET:hamper
```

Physical files also have an initial comment, so the update is line 7. Ordered URIs are `/orchard?hamper=damson`, `/orchard?hamper=plum`, `/orchard?hamper=damson`, `/orchard?crate=damson`.

## Actual observations

16 configurations: 11 native accepted, 11 Rust accepted; 10 commonly accepted, four commonly rejected, two admission differences. In the 10 commonly accepted configurations, **200/200 paired phase snapshots** agree in ordered message IDs/text/logdata/tags. These are not 200 independent configurations or random cases.

- Bare target, double-quoted target and mixed-case directive with single-quoted single-token selector `'DaMsOn'` + bare target all accept. On added-hit, BOTH phase 1 IDs are **863100,863101,863102**, with message DaMsOn/data label-retained/tag harvest; phase 2 adds **863103**, data **seen**, and all remain retained through phase 5. On added-miss and wrong-key BOTH have only **863100,863101** throughout; the second positive again has 863102/863103. Thus the new positive/negative actually discriminate update admission/execution and fresh TX state.
- Changing only target to `'ARGS_GET:hamper'` makes BOTH reject at line 7. Rust reports `SourceError::RuleAt`, `LoadErrorKind::Syntax`, line 7; native reports `Expecting a variable` at line 7. In the Include fixture BOTH attribute rejection to child `included-invalid.conf`, line 3. Rust's diagnostic range is `None`; no unsupported precision is claimed. Missing target is also rejected on both at line 7 (native prints a leading blank line, not a missing result).
- Message selector `damson` does not select retained label DaMsOn on either side. No-update control likewise has only method/URI messages. Changing target member spelling to `Hamper` STILL matches lowercase actual `hamper` on both; it is not a negative case. The original-hit control changes the original comparison to plum and has retained 863102/863103 even without an update.
- Literal control changes both label and selector to `DaMsOn.*`: both match and retain the literal label. Selector DaMsOn against label DaMsOn.* does not select it. This bounds literal-selector behavior; it is not regex coverage.
- Double-quoted multi-word selector `"golden damson"` selects the matching label and both execute normally.

### Remaining mismatch T2368-MULTIWORD (known residual, new independent input)

With rule 863102 message changed to `golden damson` and update:

```apache
SecRuleUpdateTargetByMsg 'golden damson' ARGS_GET:hamper
```

Native rejects at line 7 (`Expecting a variable`, residual `damson' ARGS_GET:hamper`). Rust accepts and on added-hit actually logs 863102/golden damson, then 863103/seen. This independently confirms the older scoped message-operand residual; it is distinct from the fixed target-quote rejection. No native transaction result is claimed after rejection.

### Remaining mismatch T2368-EMPTY-MESSAGE (new recorded admission example)

With unchanged DaMsOn rule and update:

```apache
SecRuleUpdateTargetByMsg '' ARGS_GET:hamper
```

Native accepts (`loadFromUri=4`) and all four transactions retain only method/URI controls: no 863102 or 863103. Rust rejects with typed Syntax at line 7. This is observable load parity, not merely an internal grammar difference. Preserve as a separate follow-up case unless root-cause investigation establishes a shared cause with another gap. I did not execute a prior Rust revision, so neither residual is asserted to have been introduced by #1115. No product/gap edits were authorized here; public report and archived fixtures preserve both for engineering follow-up.

## Checks, reproduction and limitations

- Build: `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity)` succeeded; normal locked `cargo build --locked -p modsec --example probe2368` and `cargo run --locked -q -p modsec --example probe2368 -- SHARED_FILE inputs.tsv` succeeded. No offline dependency mode or RUSTFLAGS override. Initial Rust consumer compilation used nonexistent `.with_body`; corrected to `.with_request_body` before all recorded paired executions. No engine failure is attributed to this consumer typo.
- Tests, separately: `cargo test --locked -p modsec --test target_update`: **57 passed**. `cargo test --locked -p modsec --test load_configuration load_error_ranges`: **11 passed**, 69 filtered. `cargo test --locked -p modsec --test phase1 three_independent_transactions -- --exact`: **1 passed**, 101 filtered, actual existing GET/POST/GET `/example`, ID1001/403 regression. All at fixed integrated main. The regression uses its existing intervention outcome assertions; it is not a native paired fixture.
- Clippy, formatting, workspace tests, coverage, official suites, Miri and random acceptance: NOT run/claimed. No production changes; no newly affected unsafe/FFI objects.
- Reproduction actually completed in a second new detached exact-main worktree, compiling BOTH consumers from source: `bash /tmp/probe2368/reproduce.sh /tmp/probe2368-clean /tmp/probe2368/recheck`. All **32 stdout files byte-identical**. All **32 stderr files** equal after per-file injective mapping of native nondeterministic unique IDs to tx1/tx2/etc. Mapping tables and both raw sets are saved. Native stderr contains its default server-log fallback; no Rust sink-equivalence claim. Initial assertion expected member-case mismatch and was corrected after actual paired observations showed both match; initial stderr byte-equality expectation was corrected to explicit transaction-ID normalization, without rerunning valid paired executions. IDs/order/text/data/tags in the public-message normalization are unchanged.
- To reproduce from source-only archive: extract its contents under `/tmp/probe2368`, check out the exact main SHA, then `bash /tmp/probe2368/reproduce.sh /path/to/checkout /tmp/new-results`. The fixed extraction location preserves absolute Include bytes; do not generate separate native/Rust configs. Programs compile anew; no executable is archived. Run `python3 /tmp/probe2368/analyze.py` to recheck initial outcomes. Each run keeps API-specific returns raw; only native nondeterministic transaction IDs are normalized for recheck stderr.
- rustc/cargo 1.100.1, Debian C++14.2.0; installed pkg-config/runtime ModSecurity **3.0.17**, linked `/usr/local/lib/libmodsecurity.so.3`. Appendix A tar SHA256 matches **f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50**. Installed reference library reused unmodified, not independently rebuilt/byte-certified against source; library hash and limited source build-feature declarations retained. Optional component coverage is not established by this study. Only allowlisted build/version/path settings collected, no environment dump.

Omissions: exact historical private bytes, prior-endpoint rerun, all target families, ByTag, uppercase actual input-member MATCHED_VAR_NAME, scalar-TX original multiplicity, chains/captures, persistence/concurrency/expiry, nonempty bodies, intervention/status equivalence, audit/error sink conformance, real policies or traffic. No instrumentation, security testing or vulnerability research. Those omissions remain unverified, not passes. The scoped #1115 target-quote repair is confirmed by new paired inputs; complete ByMsg compatibility is NOT claimed.

## Durable sandbox evidence receipts

Final complete source-only archive **9fcacf72-6a62-46dc-8aa2-5e26ee474892**, SHA256 **3b48f73844616ad3280cffe50e2545818e0a1314f152beb9f759dab50db80234** (45,305 bytes). Contains both final programs, all 16 shared fixtures, shared inputs, initial/recheck raw outcomes, normalized JSON/TSV, assertions, reproduction script, build/test/origin/version logs and this report. No executable archived. Standalone final Rust source **b94b4b05-981b-4777-a209-b207427c6225**, native source **f50dc53a-6ecf-4611-b44b-f7ad2ce9bed5**; standalone report **fccbe850-b86b-4742-9703-15dab251808b**. Initial source/fixture/raw capture was also saved immediately as **23803b41-9ac1-4ae6-8a00-3a23d71e6f82**. These are operator-accessible sandbox artifact receipts, not externally hosted URLs. Final archive and report also copied into the primary workspace's /tmp. Findings and fixture semantics are public above, not privately relayed.


<!-- kon-swarm:28783fce15110a26ced8aefa41ec5fac152e2016b5076c9a773b6cffdfa9e8b5 -->