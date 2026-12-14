# TX-004: Conditional `SecRule` `initcol:ip` evaluation order

- **Category:** Semantic compatibility difference (transaction/action ordering).
- **Status:** Confirmed local differential; correction and independent retest pending.
- **Found at:** `51d6e7487e8bd3165495ff87dbeb648599efd8b2` (PR #111).
- **Exact rules:**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:91001,phase:1,initcol:ip=198.51.100.81,setvar:IP.marker=green,pass,nolog"
  SecRule IP:marker "@streq green" "id:91002,phase:1,deny,status:420,nolog"
  ```

- **Sequence:** Independent GET, POST, GET requests from `198.51.100.81` to `/probe`, HTTP/1.1, client port 32123, server `203.0.113.9:8080`; each processes request headers. Same ruleset reused.
- **Rust observation:** First GET `Continue`; POST is immediately denied by rule 91002 (`Deny { status: 420 }`); final GET `Continue`.
- **Native observation:** v3.0.17 loads the rules (`RulesSet::load` returns 2); first GET has no intervention; POST has no intervention; final GET is denied with status 420. The installed native API's `processRequestHeaders` returns 1 on denial. `intervention()` returns 0 on non-disruptive requests; its output struct is not meaningful in that case.
- **Untouched-key control:** A separate fresh ruleset containing only a reader `SecRule IP:marker "@streq green" ...deny,status:420` was exercised from `198.51.100.99` with no preceding writer. Native load=1, process=1, intervention=0; Rust `Continue`. The absence control agrees.
- **Commands / harness:** Rust public API: `cargo run -q -p modsec --example tmpcmp --locked` (temporary example removed after execution); native C++ harness compiled with `g++ -std=c++17 /tmp/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native`, run `/tmp/native`; `pkg-config --modversion modsecurity` reports `3.0.17`. Harness source was temporary and not committed. No external traffic.
- **Evidence:** PR #111 incremental report; exact reproducible code and raw output are recorded in the follow-up PR comment. This is a bounded synthetic finding, not a claim about persistence, expiry, restart/backend behavior, dynamic macros, GLOBAL, or other collection selectors.
- **Correction status:** the paired result confirms a bounded discrepancy: native defers the conditional `SecRule`'s `initcol` effect relative to the same action list, so its later reader does not deny on the POST; a later GET sees the persisted write and denies. Rust currently exposes the value to the later rule in the same POST and denies immediately. The fresh untouched-key absence control agrees. This is not an equivalence pass.
- **Next:** permanent regression is being added separately from shared `SecAction` lifecycle work in PR #119. Integrate the shared correction, rerun the exact paired sequence and key-change control, and request independent integrated retest before closing.
