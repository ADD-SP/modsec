# GLOBAL keyed reader compatibility (GLOBAL-KEYED-READ-001)

- Category: feature gap / compatibility regression coverage
- Status: implemented locally; integration comparison and independent verification pending (do not close)
- Affected baseline SHA: `880f381d7363646ce7dea71518d67c8429716ecf`
- Scope: keyed GLOBAL readers in SecRule targets. Does not cover other persistent collections, stores, namespaces, expiry, or external persistence.
- Origin: public report/reference #7712663774; suspected distinction between compared action lists was not established by this record. No attribution to the upstream engine or report author is implied.

## Inputs

The checked-in synthetic regression uses:

```apache
SecRuleEngine On
SecAction "id:9980,phase:1,initcol:global=fruit,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:9981,phase:1,pass,nolog,setvar:GLOBAL.color=red"
SecRule GLOBAL.color "@streq red" "id:9982,phase:1,deny,status:418"
SecRule GLOBAL:color "@streq red" "id:9983,phase:1,deny,status:419"
```

POST then GET run against one compiled ruleset and its GLOBAL binding. `crates/modsec/tests/global_keyed_reader.rs` asserts both requests deny with rule 9982/status 418. This exercises dotted spelling precedence and compilation/evaluation of the colon spelling in the same ruleset. A second ruleset independently exercises colon spelling as decisive reader (rule 9986/status 419) across POST then GET.

## Observations and reproduction

- Local Rust Engine API: `cargo test --locked -p modsec --test global_keyed_reader` passes (1 test).
- Unmodified installed ModSecurity API v3.0.17: public C++ `RulesSet::load()` probe on dotted-reader list returned 3 with empty parser error; on colon-reader list returned 3 with empty parser error. Both lists use the same `SecRuleEngine`, `SecAction`, writer, action metadata (IDs, phase, pass/nolog, setvar) and read operator/action metadata; only reader target and reader rule ID/status necessarily differ. The initial compiler-only probe also passed all four directives in the combined regression ruleset.
- Public API transaction probe with one `RulesSet` per input, then POST followed by GET, observed dotted list: POST phase 1 intervention/status 418, GET phase 1 intervention/status 418; colon list: POST phase 1 intervention/status 419, GET phase 1 intervention/status 419. This demonstrates successful write and keyed read, including following transaction, on the reference implementation for both spellings. Probe built from `/tmp/probe.cpp` with `g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe`; invoked as `/tmp/probe $'SecRuleEngine On\nSecAction "id:9980,phase:1,initcol:global=fruit,pass,nolog"\nSecRule REQUEST_METHOD "@streq POST" "id:9981,phase:1,pass,nolog,setvar:GLOBAL.color=red"\nSecRule GLOBAL.color "@streq red" "id:9982,phase:1,deny,status:418"'` and likewise replacing target/status/id with `GLOBAL:color`/419/9983. Public package reports v3.0.17 (`pkg-config --modversion modsecurity`).
- Both implementations therefore accept and execute these matching benign tests. The report's purported rejection was not reproduced in this matched probe; prior original rules/action lists are unavailable here, so a difference in their metadata or actions remains a possible explanation, not a conclusion. Full public report reproduction is limited by absence of its exact inputs.

## Implementation and limits

The change adds compiler acceptance of `GLOBAL:<nonempty selector>` and resolves it to the active GLOBAL binding in evaluator, alongside legacy `GLOBAL.<name>`. Existing dotted `setvar:GLOBAL.color=red` writer is unchanged. Regression covers write, read and subsequent transaction with one ruleset, but does not establish full v3.0.17 compatibility or concurrent transaction isolation. No unrelated store or namespace changed.

Reproduce Rust case: `cargo test --locked -p modsec --test global_keyed_reader`.
Reference execution can be reproduced with the command and two exact inputs above. Reference probe was temporary and is not shipped as project production code; its binary/source lived under `/tmp`.

## Supplemental colon writer counterexample (#142 / #190 follow-up)

- Category: confirmed semantic difference / regression
- Status: locally fixed; subsequent independent main confirmation pending (do not close)
- Discovery evidence: PR #190 comments 7713947286 (reproduction) and 7713823289 (control); exact raw bundle artifact `b7054d2c-be46-4981-a08d-27be144f5846`, detailed report artifact `45766d22-6c56-41f4-8205-8e243ef85410`.
- Reproduction baseline: fixed main `8b7e0aeb3bd74d0720d0832fbec40b98c6555533`; #190 head `cbc8e118741c93e3649897e4735a3b18fb863381`.

The unmodified `colon.conf` is exactly:

```apache
SecRuleEngine On
SecAction "id:215000,phase:1,initcol:global=demo,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:215001,phase:1,setvar:GLOBAL:name=apple,pass,nolog"
SecRule GLOBAL:name "@streq apple" "id:215002,phase:1,deny,status:403,msg:'GLOBAL colon matched'"
```

The paired `dot.conf` changes only the writer and reader to `GLOBAL.name`. Independent comparison reports native v3.0.17 accepts both; POST and fresh GET deny 403 for each. Rust accepts both; dotted behavior matches, while colon POST returned `Err(State(InvalidName("GLOBAL:name")))` and later GET continued. The regression in `crates/modsec/tests/global_keyed_reader.rs` keeps the exact colon rule text, executes POST then GET on the same compiled ruleset, and asserts both deny 403. General fix: evaluator recognizes both GLOBAL setvar separators and sends the suffix to the same binding path; no rule-ID/name-specific behavior. Existing dotted and GLOBAL-keyed reader tests remain.

Reproduce with `cargo test --locked -p modsec --test global_keyed_reader`. The recorded comparator was the independent public API probe described in comment 7713947286; this implementation has not independently repeated the native comparison after the fix. Preserve that as pending independent confirmation; do not close the record until confirmed on subsequent main.


## Supplemental ordinary keyed GLOBAL unset (#T-775)

- Category: semantic compatibility fix / regression
- Status: Rust behavior implemented; local native comparative probe and independent scoped review confirm member deletion; keep the broader keyed-reader gap open.
- Scope: `setvar:!GLOBAL.label` against the active `initcol:global=fruit` binding. Does not change namespace/key lifetime, host persistence policy, or storage implementation.
- Rust change: dispatch ordinary unset through the existing bound collection `delete_for` operation. Added transition regression in `crates/modsec/tests/global_keyed_reader.rs`: seeded host value, deletion and host-visible absence, repeated/absent deletion, later set and readback in another transaction, same-key and distinct-key transactions, unrelated member/namespace controls, nonmatching method, and malformed unset runtime error. The test also includes an unrelated TX assignment in the deletion transaction. TX reads are not supported by this test engine, so it does not claim direct TX readback.
- Rust command: `cargo test -p modsec --test global_keyed_reader --locked` (6 passed) at PR head `8d6f4923c8d91634d24677dda0375f035cef3f08`; the regression remains part of the current integrated PR head.

Native v3.0.17 comparison used the unmodified installed library (`pkg-config --modversion modsecurity` => `3.0.17`; flags from `pkg-config --cflags --libs modsecurity`). Temporary public C++ probe loaded this exact rule list:

```apache
SecRuleEngine On
SecAction "id:880001,phase:1,initcol:global=fruit,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:880002,phase:1,pass,nolog,setvar:GLOBAL.label=apple"
SecRule REQUEST_METHOD "@streq DELETE" "id:880003,phase:1,pass,nolog,setvar:!GLOBAL.label"
SecRule GLOBAL.label "@streq apple" "id:880004,phase:1,deny,status:403"
```

It used `RulesSet::load`, then a fresh `Transaction` per method, `processURI("/", method, "HTTP/1.1")`, Host header, and `processRequestHeaders()`, collecting `Transaction::intervention`. Build: `g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe`; run `/tmp/probe`. `RulesSet::load` returned 4. POST => intervention/status 403, GET => 403 (writer value visible), DELETE => no intervention/status 0, following GET => no intervention/status 0. Thus an ordinary `setvar:!GLOBAL.label` removes the persisted scalar; no empty matching value remains. The Rust regression's host binding directly observed `None` after deletion, not an empty byte vector.

Limitations: this was a local synthetic probe only, with no real persistence or external traffic. It does not compare every native store detail, TX internals, expiration, concurrency, or other collections. At integrated PR head `8d6f4923c8d91634d24677dda0375f035cef3f08`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo +nightly fmt --all -- --check` were independently reported passed by reviewer agent-1815. Current post-integration rerun is recorded in the PR discussion. The checked-in Rust test is the persistent regression; `/tmp/probe.cpp` was a temporary diagnostic probe; an archived copy is artifact `7a333e8f-4212-423c-a4a4-50ec447adc16`.
## Supplemental phase-lifetime key selection (T-769 / PR #444)

- Category: phase-lifetime compatibility case; status: implementation and paired synthetic observation recorded, independent review pending. This is a focused observation, not a blanket compatibility claim and does not close the broader record.
- Input under test (synthetic fruit data only):

```apache
SecRuleEngine On
SecAction "id:990001,phase:1,initcol:global=fruit,pass,nolog"
SecAction "id:990002,phase:1,setvar:GLOBAL.label=apple,pass,nolog"
SecAction "id:990003,phase:2,initcol:global=KEY,pass,nolog" # omitted for no re-init
SecRule GLOBAL.label "@streq apple" "id:990004,phase:2,deny,status:433,nolog"
```

- Rust public API regression in `crates/modsec/tests/global_keyed_reader.rs`: phase 1 initializes fruit and writes `label=apple`; phase-2 read denies (433). Fresh transaction against same shared `GlobalCollection` without initialization continues and leaves host-observed fruit value unchanged. Added cases explicitly reinitialize to `fruit` in phase 2 (deny 432) and to `berry` (deny 433); both stores are seeded with the same apple value, so the selected namespace determines observation. Reproduce: `cargo test --locked -p modsec --test global_keyed_reader`.
- Native paired observation: installed unmodified `pkg-config modsecurity` is 3.0.17. A temporary public C++ API probe used `/tmp/native.cc`, compiled with `g++ -std=c++17 $(pkg-config --cflags modsecurity) /tmp/native.cc -o /tmp/native $(pkg-config --libs modsecurity)`, and loaded `/tmp/native_phase.conf` through `RulesSet::loadFromUri`, processed a synthetic GET through request headers and body, then read `Transaction::intervention`. For phase-2 key `fruit`, output was headers=1, body=1, intervention=1, status=433; for `berry`, headers=1, body=1, intervention=0, status=0; with phase-2 initcol omitted, intervention=1, status=433. The config was reset to the exact four directives above (omitting the initcol line in the third case) for each run. `loadFromUri` returned 4 in all cases. Thus same-key/no-reinit expose apple, while different-key selects empty berry. This comparison directly verifies phase-2 same/different selection for one transaction; the native probe did not test a second fresh transaction against the persisted native store, so that cross-transaction comparison remains unmeasured here.
- Scope limits: only one synthetic literal key/value and phase 1 → phase 2; no IP collection, expiry/deletion, arbitrary RHS, concurrency, logging, or other GLOBAL operations measured. Original reference package was independently confirmed with `pkg-config --modversion modsecurity` => `3.0.17`. Temporary probe and configs are not production code.

