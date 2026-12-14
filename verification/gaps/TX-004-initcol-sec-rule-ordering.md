# TX-004: Conditional `SecRule` `initcol:ip` evaluation order

- **Category:** Semantic compatibility difference (transaction/action ordering).
- **Status:** Bounded literal-key cases directly replayed on exact PR #111 code SHA `e7dc52583cdb0a9a07e8e778ed2ee7121eec0df3`; native v3.0.17 and Rust observations agree on the four recorded sequences and fresh-reader absence control. This supersedes the earlier integrated replay at `0a703e54da8b0eb5b7a9e018789046bb5b5917fe` for these fixtures, retaining prior observations below as history. Independent comparison of the eventual merged/current main remains pending; broader collection behavior and general persistence semantics are unverified.
- **Found at:** `51d6e7487e8bd3165495ff87dbeb648599efd8b2` (PR #111).
- **Exact rules:**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:91001,phase:1,initcol:ip=198.51.100.81,setvar:IP.marker=green,pass,nolog"
  SecRule IP:marker "@streq green" "id:91002,phase:1,deny,status:420,nolog"
  ```

- **Sequence:** Independent GET, POST, GET requests from `198.51.100.81` to `/probe`, HTTP/1.1, client port 32123, server `203.0.113.9:8080`; each processes request headers. Same ruleset reused.
- **Earlier Rust observation (conflicting expectation):** First GET `Continue`; POST was expected/observed as immediate denial by rule 91002; final GET `Continue`. That result was from the prior implementation behavior, not the native v3.0.17 baseline.
- **Native observation:** v3.0.17 loads the rules (`RulesSet::load` returns 2); first GET has no intervention; POST has no intervention; final GET is denied with status 420. The installed native API's `processRequestHeaders` returns 1 on denial. `intervention()` returns 0 on non-disruptive requests; its output struct is not meaningful in that case.
- **Untouched-key control:** A separate fresh ruleset containing only a reader `SecRule IP:marker "@streq green" ...deny,status:420` was exercised from `198.51.100.99` with no preceding writer. Native load=1, process=1, intervention=0; Rust `Continue`. The absence control agrees.
- **Reader-gating limitation:** POST's lack of a 420 in the writer/reader rules does not establish that the IP reader's condition was evaluated; native may use a different per-transaction collection view or skip that rule. Added `verification/reference-regression/ip-reader-method-control.rules` as an independent public-API control: its matched POST must produce 421, proving method-gated rules are not globally skipped. This does not prove the IP reader itself ran. Whether a conditional `initcol` changes the active view for a previously bound key versus first binding a new key remains unresolved; the existing prior-bound key case is intentionally distinct from first-binding cases.
- **Commands / harness:** Rust public API: `cargo run -q -p modsec --example tmpcmp --locked` (temporary example removed after execution); native C++ harness compiled with `g++ -std=c++17 /tmp/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native`, run `/tmp/native`; `pkg-config --modversion modsecurity` reports `3.0.17`. Harness source was temporary and not committed. No external traffic.
- **Evidence:** PR #111 incremental report; exact reproducible code and raw output are recorded in the follow-up PR comment. This is a bounded synthetic finding, not a claim about persistence, expiry, restart/backend behavior, dynamic macros, GLOBAL, or other collection selectors.
- **Correction:** Native v3.0.17 GET/POST/GET observations are no intervention, no intervention, then denial. The former immediate-POST-denial expectation was incorrect because it carried over the prior Rust behavior instead of following the recorded native result. Regression now encodes native observations for all four conditional fixtures; raw native evidence remains at `verification/gaps/native-ip-conditional/OBSERVATIONS.md`. Fresh untouched-key absence remains a separate agreeing control. No claim beyond literal-key cases.
- **Per-case reader execution control (v3.0.17, public API only):** Rebuilt the existing native probe with its request method supplied as an argv input (no source instrumentation), then ran each ruleset as POST. `ip-reader-method-control.rules` loaded=1 and POST intervened with status 421, confirming the method-gated control fires. `ip-order-prior-key.rules` loaded=4 and POST intervened with 419; `ip-order-separate.rules` loaded=3 and POST intervened with 419; `ip-order-same.rules` loaded=2 and POST had no intervention. Thus reader behavior is case-dependent: prior-bound and separate-key fixtures expose marker to the reader, while same-rule initcol+setvar does not. This is not inferable from writer request denial alone. Command: compile `sed 's/argc != 2/argc != 3/; s/"GET", "1.1"/argv[2], "1.1"/' verification/reference-regression/ip-order-probe.cpp` via `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`, then invoke probe with each fixture and `POST`. This method control distinguishes skipped method-gated rules from an IP-reader/key-binding difference without instrumentation.
- **Failure attribution on integrated Rust head `4f1aeb87532b62cbfcfefc98b37a5a6478ed2095`:** `cargo test --workspace --locked` currently has three failing assertions (not five): `matched_rule_initcol_precedes_setvar_and_following_ip_reader` expects POST denial for a *first-binding, same-writer-rule* initcol+setvar; native `writer-reader.rules` says POST continues and the later GET denies. This is a test expectation mismatch, not proof the reader ran or a same-request visibility defect. `conditional_initcol_effect_is_visible_to_later_transaction_not_same_rule_chain` and the historical GAP-0002 test instead fail on the later GET: native `tx004.rules` and `historical.rules` both deny that GET (420), so these are genuine observed Rust-vs-native regressions in cross-transaction persistence, distinct from same-transaction reader ordering. Do not collapse these two findings into one blanket immediate/deferred rule. The key-change fixture has its own separate native case (`.32` then `.33`; later GET denies), and does not establish writer behavior for a previously bound key. Existing Rust key-change assertion currently passes; retain it as a control, not as proof the other binding cases work.
- **Historical next-step note (superseded):** preserve separate key-binding cases; conditional initcol on an already-bound key and first binding must not be conflated. The integrated retest then pending is recorded below at exact `e7dc...`; only independent comparison on merged/current main remains pending.

## Exact post-empty-key-fix retest (PR #111)

Retested the exact public writer/reader sequences in a detached clean worktree at exact PR #111 Rust commit `28ef7177d714ff3a27215231e4061df347fa22bf`; this is not the earlier pre-fix transcript and not a cargo-test-only inference. Ran a temporary executable using public `Engine::load`, `Rules::transaction`, `Request` and `process_request_headers` against each committed fixture, with GET/POST/GET, `/probe`, HTTP/1.1, client `198.51.100.81:32123`, server `203.0.113.9:8080`, and one reused ruleset per fixture. The temporary source was removed after execution. Exact Rust results (method then outcome) were:

```
===historical.rules  GET Continue; POST Continue; GET Deny { status: 420, rule_id: 73302 }
===key-change.rules GET Continue; POST Continue; GET Deny { status: 403, rule_id: 900034 }
===tx004.rules      GET Continue; POST Continue; GET Deny { status: 420, rule_id: 91002 }
===writer-reader.rules GET Continue; POST Continue; GET Deny { status: 403, rule_id: 900031 }
```

These per-sequence outcomes map exactly to the independently rerun native observations above: each Rust `Continue` maps to native `intervention=0`; each final Rust `Deny` maps to native `intervention=1` with the same status (420/403). Native `processRequestHeaders` returns 1 for every request, including denials; its public intervention result supplies the denial distinction. Fixture-specific Rust rule IDs identify the corresponding reader rules. In a clean scratch checkout, `cargo test --workspace --locked` also passed, supplementary to these direct public sequence executions.

**Resolution of former outcome:** The earlier expected immediate POST denial was incorrect. Exact post-fix Rust public-API executions and native v3.0.17 executions now agree sequence-by-sequence: same-request POST is non-disruptive; persisted value is observed by the final GET. The test is fixed to the actual baseline, not weakened to preserve the old result. Key-change remains its separate `.32`/`.33` control. This resolves the historical TX-004 outcome for these exact literal-key sequences only; it does not establish broader collection semantics.

Reproduction: native `pkg-config --modversion modsecurity` = `3.0.17`; compile the native public-API harness as shown in `native-ip-conditional/OBSERVATIONS.md`, then execute it on each fixture. Rust direct-run used a temporary `crates/modsec/examples/tx004_replay.rs` in that exact-SHA worktree with `cargo run -q -p modsec --example tx004_replay --locked`; its source and worktree were deleted after use. Rust suite: `cargo test --workspace --locked`. No live traffic or instrumentation.


## Exact integrated-head paired replay (PR #111)

The earlier replay below is retained as historical evidence for `0a703...`; it is superseded for exact-head status by this replay at `e7dc...`.

## Exact PR-head paired replay (PR #111, code SHA `e7dc52583cdb0a9a07e8e778ed2ee7121eec0df3`)

The prior author reported rerunning the bounded comparison at the exact published code SHA using local ModSecurity v3.0.17 and Rust public API (no external traffic). Native harness used `RulesSet::loadFromUri`, `Transaction::processConnection`, `processURI`, `processRequestHeaders`, and `intervention`; compile command: `g++ -std=c++17 /tmp/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native`; `pkg-config --modversion modsecurity` reported `3.0.17`. Rust direct replay called `Engine::load`, `RuleSet::transaction(Request)`, and `process_request_headers`; command `cargo run -q -p modsec --example tx004_replay --locked`, temporary source removed after execution. Committed fixture inputs reside in `verification/gaps/native-ip-conditional/`. Requests were independent GET/POST/GET `/probe` HTTP/1.1 transactions with client `198.51.100.81:32123` and server `203.0.113.9:8080`, reusing each ruleset.

| Fixture | Native load; GET/POST/GET intervention/status | Rust GET/POST/GET |
|---|---|---|
| `historical.rules` | 2; 0/0, 0/0, 1/420 | Continue, Continue, Deny(420,73302) |
| `key-change.rules` | 3; 0/0, 0/0, 1/403 | Continue, Continue, Deny(403,900034) |
| `tx004.rules` | 2; 0/0, 0/0, 1/420 | Continue, Continue, Deny(420,91002) |
| `writer-reader.rules` | 2; 0/0, 0/0, 1/403 | Continue, Continue, Deny(403,900031) |

Fresh untouched-key reader control: native load=1, GET from `198.51.100.99` intervention=0/status=0; Rust `Continue`. These observed results agree for these exact cases: writer POST is non-disruptive and final GET observes the value. The separately documented native method-gated control remains only a dispatch control, not proof of reader execution in every fixture. Direct Rust replay source/output was temporary and is not archived as an executable; these are prior-author observations, not an independent rerun by the present editor. Dynamic macros, GLOBAL, expiry, restart/backend and broader collection behavior remain unverified. The reported workspace locked tests, `RUSTFLAGS='-D warnings' cargo build --workspace --locked`, all-target locked Clippy with `-D warnings`, nightly fmt check, and `git diff --check` passed on that exact SHA per the prior-author comment. Independent comparison on the merged/current main is still pending.

Repeated from the integrated checkout whose `git rev-parse HEAD` is `0a703e54da8b0eb5b7a9e018789046bb5b5917fe` (base parent `d479f11570c5a5bcd29ca243ade8bf0225d32072`). Native harness source `/tmp/native.cpp` uses `RulesSet::loadFromUri`, `Transaction::processConnection`, `processURI`, `processRequestHeaders`, and `intervention`; build: `g++ -std=c++17 /tmp/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native` (`pkg-config --modversion modsecurity` = `3.0.17`). It was run as `/tmp/native <fixture.rules>` over the four fixture files in `verification/gaps/native-ip-conditional/`. Rust direct replay used a temporary public-API example, `cargo run -q -p modsec --example tx004_replay --locked`, then removed it; each fixture was loaded by `Engine::load` and three independent `Request` transactions were executed in GET/POST/GET order with matching URI, protocol, address and ports. No external traffic.

| Fixture | Native load; GET/POST/GET (intervention/status) | Rust public API GET/POST/GET |
|---|---|---|
| `historical.rules` | 2; 0/0, 0/0, 1/420 | Continue, Continue, Deny(420, 73302) |
| `key-change.rules` | 3; 0/0, 0/0, 1/403 | Continue, Continue, Deny(403, 900034) |
| `tx004.rules` | 2; 0/0, 0/0, 1/420 | Continue, Continue, Deny(420, 91002) |
| `writer-reader.rules` | 2; 0/0, 0/0, 1/403 | Continue, Continue, Deny(403, 900031) |

Fresh untouched-key reader control: native reader-only ruleset load=1, GET from `198.51.100.99` intervention=0/status=0; Rust returns `Continue`. Native control uses the same C++ API and inputs as the fixture harness; Rust control uses `Engine::load` and the same public request API. Results above are reproduced at this integrated head and match native for these specific cases. The persisted value in these sequences is only observed by the final GET; the first-binding conditional writer POST itself is non-disruptive. The method-gated 421 control remains a separate reader-dispatch control. No conclusion about expiry, restart/backend, macros, GLOBAL, or general collection semantics.
