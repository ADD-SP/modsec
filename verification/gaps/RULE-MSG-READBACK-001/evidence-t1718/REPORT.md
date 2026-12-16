# T-1718 participating native measurement

## Status and provenance
Measured by agent-4107 for the T-1718 author, not independent verification,
not a PR review, not Rust before/after evidence and not integrated acceptance.
Read public PR #869 comment #7764916991, describing the integrated
443e711a08a35476acbd0d7b62dc618a00df8c2e comparison, before constructing this
ordinary synthetic fruit-label reconstruction. The public comment does not
contain complete original configurations. These are equivalent controls, not
a claim to possess its original hidden/private fixtures. Sources and exact
physical inputs are included. No repository file was edited.

All 92 native client invocations exit 0: 84 configs load and execute eight fresh
transactions each (672 transactions), eight configs are rejected at load.
The eight intentional final error fixtures are explicit empty literal metadata
declarations, msg:'' / logdata:'', not dynamically evaluated empty metadata.
Their rejection was found while assembling the controls and is retained,
not an inferred Rust finding or a proposed load-validation change.
No native runtime failure occurred in the accepted fixtures.

## Key actual outcomes
The same ruleset is reused for PUT, GET, PUT, PATCH, GET, PATCH, POST, DELETE.
Guarded SecRule only executes on PUT. SecAction executes unconditionally.
All requests use URI /nectarine, HTTP version 1.1 in processURI, loopback
127.0.0.1:12400 -> 127.0.0.1:80. No headers/bodies are supplied, response input
is 200 HTTP/1.1. Every lifecycle call is invoked. processURI gets URI, METHOD,
VERSION in that order despite its installed header parameter naming.
URI and method witness rules validate this.

1. All six primary SecAction logdata fixtures (RULE.logdata and RULE:logdata,
literal nectarine / present crate-%{TX.label} / missing-label same template)
assign a PRESENT EMPTY TX.saved, not absent and not the declared label.
The retained source message data still is nectarine / crate-quince / crate-.
Ordered PUT messages: 917211 source, 917212 present, 917213 readback with
stored=[], 917219 URI witness, 917220 method witness. No 917214 literal-equal,
917215 template-equal or 917216 crate- witness. GET emits the first four
without method witness and still has present-empty TX.saved.

2. Guarded SecRule with the ordinary case-sensitive lowercase member copies
nectarine, crate-quince, or crate- for the corresponding literal/present/missing
case, for BOTH dot and colon. In particular ordinary RULE:logdata missing TX.label
copies crate- without runtime failure. Ordered PUT IDs add 917214 for literal,
917215 for present, 917216 for missing. GET does not execute this source:
TX.saved is MISSING, 917217 absence witness and 917219 URI witness emit.
The second PUT repeats the first exactly in semantic snapshot.
This preserves ordinary SecRule nonempty behavior and fresh transaction isolation.

3. Empty vs missing: empty_label uses actual assignment
setvar:TX.label=%{TX.unset_label}; native host collection readback confirms
present empty TX.label. Missing-label has no label assignment and host readback
confirms absent. Both form crate- in ordinary metadata interpolation.
dynamic_empty metadata is %{TX.unset_label}; absent metadata has no declaration.
Both copy a present-empty saved value when source executes. They are NOT the
same input as the rejected literal-empty declaration. Count/message readbacks
distinguish absent saved from present-empty saved.

4. msg controls mirror the declaration-kind difference: ordinary SecRule
RULE.msg/RULE:msg copies its evaluated declaration; SecAction copies present-empty.
Direct-projection fixtures use msg:nectarine, logdata:self=[%{RULE.msg}] (or colon),
and separately setvar saved from RULE.msg. Ordinary PUT source data is self=[]
while downstream stored=[nectarine]. SecAction source data is self=[] and
downstream stored=[]. Do not substitute direct retained projection for RHS
execution.

5. Family versus member: native rule.logdata / rUlE.logdata and colon variants
copy ordinary nonempty SecRule metadata, whereas RULE.LOGDATA / RULE:LOGDATA
copy present-empty even when source retained data is nonempty. rUlE.msg copies
ordinary metadata; RULE.MSG copies present-empty. SecAction is present-empty
for every sampled spelling. This does NOT justify blanket member casefolding.
Mixed-family Rust errors remain the author's separate residual scope;
this native-only run makes no claim about Rust fixes or typed Rust errors.

## Evidence and reproduction
Extract the archive into /tmp/t1718 in a standard scratch environment.
Use commands.sh from that directory (compile then run/check; do not execute any
archived binary; none is included). Single primary example:
  ./native /tmp/t1718/fixtures/action-RULE_dot_logdata-literal.conf
Canonical missing template:
  ./native /tmp/t1718/fixtures/rule-RULE_colon_logdata-missing.conf
Author replay must pass these SAME physical fixture pathnames to its Rust
before/after clients and keep separate locked Cargo target directories.
The author owns Rust evidence, assertions, bilingual ledger/docs and PR work.

index.json lists every fixture and control category. runs.json records file
SHA-256 and process exit. Each raw/*.stdout has exact config bytes as hex,
native runtime version, actual load result/error, ordered host callbacks as hex,
all lifecycle return integers and actual transaction readbacks. EVENT lines read
public retained tx.m_rulesMessages via modsecurity/rule_message.h, using
m_rule.m_ruleId, m_message and m_data. TX lines use public m_tx_collection
resolveFirst; missing is represented distinctly from present empty.
Snapshots after request headers and logging agree; HOST IDs match their event
sequence. normalized.json decodes messages and data, retains full host strings,
and preserves transaction and event order. summary.tsv is compact PUT/GET
readback. Only snapshots and IDs/values are used in checks; no outcome is inferred
solely from native return integers. check.py validates controlled expected values,
presence, downstream witnesses, URI/method controls and fresh repeat. No timestamp
normalization is used by the actual assertions. Raw host text retains timestamp/
unique-id values and source paths.

Environment and optional components: environment.txt, optional-components.txt.
Tar SHA-256 matches required f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
pkg-config and runtime both identify 3.0.17; ldd resolves /usr/local/lib.
integrity.py compared 564 archived source/header .cc/.h files present in supplied
source tree plus seven installed API headers against source: 571 match, zero
mismatches. Native installed library was not rebuilt, altered or instrumented;
binary provenance beyond the supplied environment is not independently proved.
Compile succeeds with C++17, Wall Wextra Werror.

Local published CHANGES advisory identifiers, native Apache-2.0 license and
supplied official source archive provenance were checked read-only. See
local-notices.txt/environment.txt. Not a comprehensive live advisory audit;
no network operation, dependency admission or production dependency change.
cargo audit and cargo deny optional and not executed. No Rust checks claimed.

## Failed fixture assembly and limitations
Initial empty_label attempted a bare empty setvar RHS, rejected at load.
Its eight exact initial configs/raw outcomes and failed summarizer traceback
are retained in preliminary-empty-label/. Corrected by evaluating missing
synthetic TX.unset_label to an actual empty value, then reran all 92 final
fixtures successfully through the checks. Explicit empty metadata literal also
rejects and remains an error control; dynamic_empty is separate, not a weakened
load assertion. No work on the #873 load-validation implementation was performed.
An initial optional-component lookup used the nonexistent root config.h path;
the correct src/config.h and Makefile selection were then used. No evidence
depends on that failed lookup.

Only ordinary phase-1 synthetic fruit labels and local C++ API calls.
No policies, security tests, intervention API/status observation, attacks,
credential/session handling, vulnerability investigation, instrumentation,
network traffic or live interactions. The 200 response is input, not measured
intervention. No audit/error file sink is configured; ordered server callback
and retained messages are observed. No chains, persistence, later-phase rule
semantics, official/CRS suite, arbitrary grammar or exhaustive macro case space.
No production FFI/unsafe change or indirect §6.4 impact introduced by this
scratch-only reference consumer; implementation impact remains the author's duty.
This is participant design measurement only.
