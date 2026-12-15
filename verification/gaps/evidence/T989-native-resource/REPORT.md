# T-989 participating-designer native measurements

Native-only research; no Rust code, repo edits, independent Rust verification, safety assessment, network traffic, live target, or instrumentation. Synthetic offline fruit labels only. All authoritative measurements use the installed unchanged v3.0.17 public C++ API.

## Provenance and reproduction

Public report: ADD-SP/modsec PR #533 issue comment 7742474297, read via authorized read_discussion. It reports native LOAD=1 for RESOURCE key token %{TX.key}, but does not publish all macro-control bytes inline. Download of referenced artifact 882acaad-513b-4877-b113-5c24245d7776 returned "artifact unavailable". Therefore **every fixture here is reconstructed/synthetic**, not claimed byte-identical to the old control. The exact macro token is retained. The old comment explicitly did not execute its macro control. This artifact now supplies actual execution evidence, not an inference from load acceptance. The reported old Rust version was 5dd8896928c8aafca48c960a8d8486043d9b0d81. No Rust measurement is made here.

Unpack this artifact in /tmp so files reside at /tmp/t989. Run:

    cd /tmp/t989
    ./reproduce.sh
    ./client /tmp/t989/fixtures/fruit.conf

The script compiles client.cc using:

    c++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client

Then it runs **each actual preserved fixtures/*.conf** as the input path, separately, saving stdout and stderr to outcomes/. No generated fixture input is needed. Configs are self-contained; no Include, remote input, audit file, request body bytes, identity labels, or external server. Each client process loads one config once, then creates fresh transactions with methods GET, POST, PATCH, GET in that order, URI /fruit, version 1.1. processURI arguments are URI, method, version (the header parameter names are misleading). It runs request headers then request body on each. Engine/rules/store live across those four transactions in that process, never between separate fixture processes.

The client reads retained public tx.m_rulesMessages through modsecurity/rule_message.h: rule ID, phase, message, data and match description. No private state/key getter is used. It prints the **entire retained list** at each phase snapshot, so identical records under BODY can be previously retained HEADERS records, not new matches. Final client prints m.getPhase() directly (1 = configured phase 1, 2 = configured phase 2). Files under exploration/ are exploratory and NOT authoritative final measurements: their early client incorrectly printed getPhase()+1, and some fixture bytes were subsequently corrected. outcomes/ and the delivered fixtures/client are authoritative.

environment.txt preserves package/runtime version, compiler/OS, source archive and shared-library hashes, dynamic libraries and environment. Archive hash equals required f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Runtime reports ModSecurity v3.0.17 (Linux); pkg-config 3.0.17, /usr/local. Full upstream build config.log/configure.log are in upstream-metadata/. Sources/license/advisory mentions checked offline against bundled upstream CHANGES and Apache-2.0 LICENSE (preserved); no fresh registry/advisory service access, no assertion of exhaustive current advisory clearance. No dependency added/upgraded and no production libmodsecurity linkage is proposed.

## Actual retained observations

For all accepted non-deny fixtures: URI, HEADERS, BODY return 1; intervention false/status 0. For known-answer.conf: GET/POST/PATCH/GET yield no intervention / intervention 403 / none / none. This controls the method and phase path.

Notation below quotes exact m_data member labels, not an alleged native binding getter. Each label ending |pear-label also has m_match naming the same RESOURCE variable and value. Unless noted the four fresh transactions give the same labels after HEADERS.

| Fixture | Native outcome |
|---|---|
| macro-load-exact-reconstruction.conf | LOAD 1. Exact reconstructed minimal token %{TX.key}; no member action/selector, so no member/key evidence. No final newline. |
| macro-load-only.conf | LOAD 1; reconstructed base config plus same token. No member message; load alone proves no effective key. |
| default.conf | LOAD 2; no initcol. Later write + selector => RESOURCE:::::marker|pear-label. |
| missing.conf | LOAD 4; initcol:resource=%{TX.key}, no TX.key. => RESOURCE:::::marker|pear-label. Separate &TX:key @eq 0 emits missing, confirming missing rather than empty-present. |
| empty-from-macro.conf | LOAD 4; setvar:'tx.key=%{TX.absent}' creates present empty TX.key. &TX:key @eq 1 matches, logdata key=[]; member => RESOURCE:::::marker|pear-label. Thus an expanded empty key is usable for member writes/selectors, not silently a missing write. |
| fruit.conf | LOAD 3; same SecAction sets TX.key=lime and initcol:resource=%{TX.key}; later separate action writes marker. => RESOURCE:lime::::marker|pear-label. |
| literal-fruit.conf | LOAD 3; literal lime binding, same later write/selector => RESOURCE:lime::::marker|pear-label. |
| prefix.conf | LOAD 3; TX.key=plum and basket-%{TX.key}-fruit => RESOURCE:basket-plum-fruit::::marker|pear-label. |
| prefix-missing.conf | LOAD 3; same prefix/suffix, TX.key absent => RESOURCE:basket--fruit::::marker|pear-label. |
| two-macros.conf | LOAD 3; %{TX.key}-%{TX.key}, TX.key=lime => RESOURCE:lime-lime::::marker|pear-label. |
| rule-fruit.conf | LOAD 4. SecRule owner binds only POST; later write/selector labels GET empty-prefix, POST lime, PATCH empty-prefix, GET empty-prefix. |
| deferred-tx-value.conf | LOAD 4. Prior rule TX.key=lime, next SecAction lists initcol then setvar:tx.key=plum. Later member label is RESOURCE:plum::::marker|pear-label. Native evaluates binding after that same action list's setvar, not at textual position or load time. |
| phase2.conf | LOAD 6. Phase 1 write and selector => RESOURCE:::::marker|pear-label at HEADERS. Phase 2 initcol, separate phase 2 write, selector => RESOURCE:lime::::marker|plum-label newly at BODY. |
| absent-member.conf | LOAD 2; binding lime but no marker write; selector emits no message. Lack of selector message is not evidence that binding failed. |
| same-rule.conf | LOAD 2. Same SecAction contains set TX lime, initcol macro, set RESOURCE marker. Later selector emits nothing. |
| same-rule-old-binding.conf | LOAD 4. Same rule as preceding case, then selector under lime emits nothing; later bind using missing macro, second selector emits RESOURCE:::::marker|pear-label. Direct observable control that same-rule marker write targeted old/default empty prefix, before deferred new binding took effect. |
| reuse-clean.conf | LOAD 3. POST-only binding rule and separate POST-only write, with unconditional selector: GET none, POST RESOURCE:lime::::marker|pear-label, PATCH none, GET none. Binding did not remain selected in later fresh transactions. This does NOT prove lime member deletion. |
| reuse.conf | LOAD 2. POST-only same-rule bind+write, later selector: first GET none, POST none, PATCH and final GET RESOURCE:::::marker|pear-label. Ordinary empty-prefix member survives in process store, distinct from transaction-local selected-key ownership. |
| literal-empty.conf | LOAD 1 when terminal initcol:resource= is last rule (including one trailing newline). No member observable; do NOT infer effective empty key from this load. |
| literal-empty-effect.conf | LOAD -1 when the same terminal-empty binding is followed by member-write and selector rules. Syntax error unexpected Id. This is parser/context-sensitive behavior; old blanket claim 'native rejects empty literal' cannot be generalized from its unavailable control. No requested literal behavior change should be inferred without an explicitly scoped follow-up. |
| empty-rejected.conf | LOAD -1 for direct setvar:tx.key= followed by comma/initcol. Not a measured empty TX value. |
| empty.conf | LOAD -1 for setvar:'tx.key=' followed by comma/initcol. Also not a measured empty TX value. Use empty-from-macro.conf for valid empty-present behavior. |

## Interpretation and limitations

The bounded TX fruit macro slice should expand at owner execution after that owner's ordinary setvars, respect match/phase ownership and transaction-local selection, and preserve empty expansion as the observed empty prefix. Repeated expanded variables and literal prefix/suffix work in measured cases. This is design evidence, not independent verification of the author's implementation.

Empty-expanded and absent-expanded bindings produce the same observable member namespace as default; no claim that a native host getter distinguishes these states. Existing Rust API None vs Some("") policy is a separate public representation decision as long as applicable observable behavior remains correct. Member action/selector support remains a later Rust slice; native-only member fixtures must not be presented as Rust-supported shared fixtures.

All inputs, exact client and raw outputs are retained. No full macro syntax, binary/non-UTF8, other collections, expiry, concurrent/store configuration, response phases, full message/audit compatibility, or complete engine compatibility claim. The parser anomaly around empty literal is only a local load observation with retained exact inputs, not a security finding or security test. No offensive or vulnerability research was done.
