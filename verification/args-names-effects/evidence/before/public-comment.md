# Independent integrated-main comparison of PR #1084

## Endpoint and method
Actual initial scratch product checkout and final primary scratch endpoint: 7af709477f76589d8073b2cd09b5eee53c9d2809. A fresh isolated local clone also checked out/asserted that full SHA and successfully rebuilt/reran the complete comparison. Verified merged PR #1084 head b3f794e9860b06613714115ccfb88b25df906654 is an ancestor. Historical measured-main endpoints e1df8329bdc94e1d4db58aa77d39b56193d37c60 (#1074/T2246) and d51f6b1e69ef31fa880991cc476f0ba2b0d32a51 (#1082/T2255) are verified ancestors; their reports are context, NOT re-executed historical revisions. Verified public PR heads #1074 ceba4550c335346f945d016d490600dd4d8de300 and #1082 679979823ba2881cf994e1be11a616b5d5887fe5 occur in the respective historical endpoints.

Located the two new request_fields regressions and checked-in evidence/client.cpp before independently writing the two temporary public API consumers. No product edits. Both programs read precisely the SAME physical .conf and .tsv files; reproduction hashes before and after agree. Five configurations, 18 sequential fresh transactions, five ordered phases per transaction. New inputs use ordinary Peach/Apricot/Pear/Fig/Plum labels, different from author inputs; both positive and values-only negatives actually executed.

Request: POST, HTTP/1.1, URI and body verbatim from shared TSV; only request header Content-Type: application/x-www-form-urlencoded. Native processURI(uri, method, version) ordering is checked by method/URI known-answer rules 229001/229002 in the new matrix. Response: 200, HTTP/1.1, no response headers/body. No connection-phase invocation in either client. Rust attaches borrowed request body on construction but exposes it at phase 2; native appends it just before phase 2. Each configuration is loaded once per process and reused across fresh transactions; TX is not shared between transactions.

Only pass/log rules, local synthetic fixtures, public retained native m_rulesMessages and Rust tx.messages(). No intervention calls, instrumentation, live traffic, security testing or policy corpus.

## Results
- Exact public #1074 comment 7800033119 minimal 224700–224702 bytes were retained and executed, including both original inputs. Both clients now produce ordered final IDs [224700,224701] for POST /orchard?RamBuTan=rose with body Fig=amber; logdata preserves ARGS_NAMES:RamBuTan. The values-only negative produces no messages. All phase snapshots agree.
- #1084 mixed-case 225009/225013/225012 control, with original query/body and a mirrored reverse ordering, agrees across all snapshots. Original ordering retains ARGS_NAMES:rambutan and fires 225013; reverse retains ARGS_NAMES:RAMBUTAN and fires 225012. These rules are pass/log equivalents of the nolog test, deliberately making their effects visible.
- New matrix has 296 ordered final retained records per client, identical ordered IDs. All 31 bare-name immediate identity/value records agree. Bare combined names select last successful original spelling, not transformed text: query order PeAcH,PEACH,peach yields phase-1 peach; mirrored reverse yields PeAcH. Combined phase 2 includes query then body, whose last matching spelling wins. GET and POST source-specific bare controls preserve their respective last spelling. Phase-1 POST names are absent for both bare and literal controls. Body-only/query-only visibility agrees.
- The new matrix is NOT equal: 140/296 final semantic records differ, confined to counter multiplicity and literal identities/derived TX. Negative and later fresh-negative have no name matches, all later counters zero on both.
- Repeated effect multiplicity remains independently observable (T2255-NAMES-DUPLICATE-002 followup), including ordinary bare combined names; it must NOT be confused with first/last identity. For three identical query names and two identical body names, each client retains one 229101 message with the SAME ARGS_NAMES:PeAcH=peach. Later TX readback by actual rules observes native hits=5 versus Rust hits=1 and fires DIFFERENT IDs. For the matrix GET and POST controls, corresponding native counts are 3 and 2 versus Rust 1 and 1. Distinct Peach/PEACH candidates likewise execute native effects multiple times, not only byte-identical duplicates.
- Literal identity remains different, separately from bare identity: native retains first case-insensitive source spelling; Rust retains literal selector spelling. Reversing PEACH,Peach changes native identity to Peach, while Rust remains PeAcH. GET and POST literal controls show the same separately retained distinction. No name-pattern selectors were tested.

## Minimal repeated-effect shared rule file (duplicate.conf)
```apache
SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecAction "id:229100,phase:1,pass,nolog,setvar:tx.hits=0"
SecRule ARGS_NAMES "@streq peach" "id:229101,phase:2,pass,log,t:none,t:lowercase,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.hits=+1"
SecRule TX:hits "@eq 5" "id:229102,phase:3,pass,log,msg:fruit,logdata:'%{TX.hits}'"
SecRule TX:hits "@eq 1" "id:229103,phase:3,pass,log,msg:fruit,logdata:'%{TX.hits}'"
```
POST /basket?PeAcH=pear&PeAcH=plum&PeAcH=fig; body PeAcH=pear&PeAcH=plum.
Native ordered events: phase 2 ID229101 ARGS_NAMES:PeAcH=peach; phase 3 ID229102 logdata 5.
Rust ordered events: phase 2 ID229101 SAME logdata; phase 3 ID229103 logdata 1.
Negative /basket?Pear=peach; body Fig=peach: neither client has any message.

## Minimal literal shared rule file (literal.conf)
```apache
SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecRule ARGS_NAMES:PeAcH "@streq peach" "id:229110,phase:1,pass,log,t:none,t:lowercase,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.saved=%{MATCHED_VAR_NAME}"
SecRule TX:saved "@streq ARGS_NAMES:PEACH" "id:229111,phase:3,pass,log,t:none,msg:fruit,logdata:'%{TX.saved}'"
SecRule TX:saved "@streq ARGS_NAMES:PeAcH" "id:229112,phase:3,pass,log,t:none,msg:fruit,logdata:'%{TX.saved}'"
```
POST /basket?PEACH=pear&Peach=fig; body Fig=plum.
Native: phase 1 ID229110 ARGS_NAMES:PEACH=peach; phase 3 ID229111 ARGS_NAMES:PEACH.
Rust: phase 1 ID229110 ARGS_NAMES:PeAcH=peach; phase 3 ID229112 ARGS_NAMES:PeAcH.
Reverse query: native phase-1 identity Peach (neither phase-3 equality matches); Rust still PeAcH and ID229112.
Values-only negative /basket?Fig=peach with body Pear=peach: no messages.

## Reproduction and checks
Extract source-only bundle under /tmp, then:
SOURCE=/path/to/repository bash /tmp/probe2290/reproduce.sh
This clones an isolated exact product revision; compiles both sources; runs each pair with shared physical files; checks fixture hashes; writes raw, decoded, differences and finite assertions. It was actually executed successfully (exit 0) in a fresh clone this turn. No archived binaries or scripts from others were executed.

Native: c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native.
Rust: cargo build --locked -p modsec --example independent2290; cargo run --locked -p modsec --example independent2290 -- shared.conf shared.tsv. Normal locked resolution, never offline.
Build: both source consumers passed; separate RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example independent2290 passed.
Tests: cargo test --locked -p modsec --test request_fields transformed_bare_args_names passed, 2 executed/96 filtered, in original scratch and fresh clone. Broader product/workspace suites not executed.
Clippy: not run. Formatting: not run. Coverage: not run.
Initial pre-fixture smoke execution deliberately supplied nonexistent files and panicked in the temporary consumer; preserved initial log. Actual fixture runs and clean reproduction all exited 0. No product failure inferred from that adapter error.

## Provenance and limitations
Runtime/pkg-config ModSecurity 3.0.17; rustc/Cargo 1.100.1; Debian C++ 14.2.0. Official archive SHA-256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 verified. 1449 archive C/C++ source/header members match installed source tree; installed shared library SHA-256 e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0 matches original build-tree library. Selected native compile feature macros and pkg-config flags retained. Native itself was not rebuilt. Scratch used default preheating/shared compilation cache; isolated clone is source-clean, NOT a cache-free build claim.

Raw MSG lines retain cumulative ordered snapshots at every phase with ID, hex message, hex logdata. Decoding only converts hex strings to text; phase-5 final counts do not count repeated snapshots as new messages. Native phase returns are actually observed 1, Rust Ok(Continue); success integers alone are not compatibility evidence. Later TX results are observed through subsequent rules/messages on both APIs, not inferred native typed getters. No assertion about unconnected internal candidate order.

Audit logging disabled. Native stderr retained, but full audit/error-log fields, message severity/metadata beyond ID/message/logdata, direct native typed TX host readback, capture/chain/multiMatch, persistence/expiry/concurrency, JSON/multipart, other transforms, patterns, unsafe safety and complete API coverage are not assessed. No official/CRS/full acceptance run. Findings are finite integrated-main observations, not attribution that #1084 introduced the residuals, not final acceptance, gap closure or general parity. Existing public #1082 comment 7800732748 is context for the duplicate gap; this is fresh expanded bare/literal/query/body evidence, not a duplicate historical report.

Preserve bare identity, literal identity and repeated-effect gaps separately. Source-only final bundle includes both final executable sources, all five shared configurations/inputs, Cargo.lock, reproduction/build commands, provenance, raw stderr/stdout, normalized observations, differences and this report.


**Durable final source-only evidence:** artifact `8f7ecbbb-649a-4c90-b7f0-ed579f11ba5a`, SHA-256 `ce689a421665fc6678943d542f3a0ff43b99a8a8feee85bbc08090e40cf649cc`; English report artifact `2d47c53a-c1f0-4aac-bd35-d41db4a29eb4`. These supersede interim packaging artifacts. Both complete final sources and all shared files/raw observations are included, no binary needed. This report is new independent post-merge evidence on the fixed integrated main, not a PR-head execution or approval.


<!-- kon-swarm:ac71dd2c77fcf8505e7a5ab330046485378ee6ad88ace375e00a881abada4895 -->