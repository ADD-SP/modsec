# TX-004: Conditional `SecRule` `initcol:ip` evaluation order

- **Category:** Semantic compatibility difference (transaction/action ordering).
- **Status:** Historical Rust expectation corrected against preserved native v3.0.17 observations; independent integrated retest pending.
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
- **Next:** implement action timing compatible with the native sequence and rerun local regressions; independent integrated retest remains required before closure.
