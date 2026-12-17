## Independent new paired observations on integrated main — PR #1098

# Independent offline public-consumer comparison of merged PR #1098
Not acceptance, a merge decision, or section 6.4 Safety evidence.

## Fixed versions and origin
Actual primary and scratch product HEAD: bd0a0d9f6f94e3f55f4a9b3f519ec29f74275ee0.
Its first parent is 34482c9ce239322e5d5be15df22922aa3a923cb2; second parent is PR #1098 published head 5c0854edaa7a497928e7e0b677fddadae9d78b21.
Independent comparison compiles each endpoint from source, in separate target directories.
No product edits. Only a temporary uncommitted example in scratch; parent has its own identical temporary example.
Installed native reference: pkg-config 3.0.17 and runtime ModSecurity v3.0.17 (Linux).
Supplied source tar SHA-256 matches f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
See origin.txt, revision.txt, parent-revision.txt, native-link.txt, Cargo.lock and build/run logs.

## Design and actual execution
Started with the exact delta: header_bridge.rs adds the owned decoder unit test
decodes_owned_ready_empty_and_unavailable_results; no new integration-test file in this merge delta.
Inspected existing header_candidate_setvar modules / early_response_headers tests and the checked-in
verification/t1532-keyed-response/native/native.cpp public native source example, then independently wrote
these clients and rules. No archived executable or script was run.

Both programs read exactly the physical rules.conf and inputs.tsv under the same root argument.
Nested configuration rules.conf and flat control simple/rules.conf differ only by ((Salak)) -> Salak
inside selectors. Neither program generates rules. Full shared bytes, hashes, and inputs are retained.
Each configuration has one ruleset per client, reused across nine fresh transactions in the input-file order:
positive, reverse, negative, absent, fresh, asymmetric, asymmetric-reverse, samecase, samecase-reverse.
The same header list in each row is supplied in the same order to request and response.
GET /fruit-conformance HTTP/1.1; 127.0.0.1:1234 -> 127.0.0.1:80; response 200 HTTP/1.1.
Neither body is supplied. Connection, request headers, request body, response headers, response body,
logging are processed in order; response headers/status/protocol are supplied after phase 2.
The APIs express initial request attachment differently (Rust Request constructor vs native processURI/addRequestHeader).
Known-answer 780001 is actually logged in every transaction by both clients with /fruit-conformance|GET,
confirming native processURI(uri, method, version) argument order.
Only ordinary local fruit-label pass/log/setvar rules, lowercase transformation, headers and messages.
No traffic, intervention calls, instrumentation, failure induction, stress or private/unsafe API calls.

## Outcomes (both configurations)
Native loadFromUri actually returns 43; Rust Engine.load succeeds.
Every transaction: native connection / phases 1,2,3,4,5 return 1 (URI also 1);
Rust connection / phases 1,2,3,4,5 return Ok(Continue).
These native integers are not substituted for native intervention/status outcomes; none were queried.
All paired rule IDs, msg and data were actually read from tx.messages() and public m_rulesMessages.
Rule logs and TX.trace snapshots, not phase integers alone, form the comparison.
Native stderr additionally retains original server log output (nondeterministic unique IDs are NOT rewritten).

For each config, retained message counts Rust/native:
positive 25/27, reverse 25/27, negative 18/19, absent 15/15, fresh 19/19,
asymmetric 25/27, asymmetric-reverse 25/27, samecase 25/27, samecase-reverse 25/27.
All selected bare-value, bare-name, literal and absent-control message/effect subsequences agree in all 18 paired
transactions. Full ordered retained messages agree only for absent and fresh (4/18 total).
This does NOT label the other 14 transactions compatible.
Every complete Rust output (including readbacks and per-phase results) equals the separately compiled parent
byte-for-byte for all 18 transactions. The final parent/main comparisons used separate target directories,
not the initially explored shared target directory. Thus none of these observed differences is newly caused
by #1098 in this measured scope.

## Discriminating observations, exact order and associations
In samecase: X-Salak=Salak;X-Sapote=Sapote;X-Salak=Feijoa.
At phase 3, 780405 (single regex selected values) retains:
- native RESPONSE_HEADERS:X-Salak=feijoa
- Rust   RESPONSE_HEADERS:X-Salak=salak
The immediately following 780444 effect snapshot is IDENTICAL:
seed/RESPONSE_HEADERS:X-Salak:salak/RESPONSE_HEADERS:X-Salak:feijoa
Reversed duplicate values invert the retained disagreement:
native ...=salak, Rust ...=feijoa; identical effect sequence becomes
seed/RESPONSE_HEADERS:X-Salak:feijoa/RESPONSE_HEADERS:X-Salak:salak.
Literal selector 780409/780448 remains a different consumer: samecase effect order is
seed/RESPONSE_HEADERS:X-Salak:feijoa/RESPONSE_HEADERS:X-Salak:salak on BOTH clients.
This is the pre-existing retained regex-logdata family publicly described by unmerged #962,
not a reversal of the actual single-regex effect order and not a claim about that PR's current candidate.
As of read_pr, #962 is open/unmerged at 207ca0317c5882006e244719dca590f037a706dd.

Mixed-case asymmetric retains paired name/value disagreement too:
native 780405 RESPONSE_HEADERS:x-salak=feijoa, Rust RESPONSE_HEADERS:X-Salak=salak;
native 780407 RESPONSE_HEADERS_NAMES:x-salak=x-salak, Rust ...:X-Salak=x-salak.
The 780444 trace on both is
seed/RESPONSE_HEADERS:X-Salak:salak/RESPONSE_HEADERS:x-salak:feijoa.
Do not equate names metadata to transformed values or infer native internals from this.

Other pre-existing observed differences, not attributed to #962:
- Request slash-selector rules 780205/780207 do not retain matching messages in Rust, and their
  780244/780246 traces stay seed; native has actual matching messages/effects. This also occurs in the flat
  ^X-Salak$ control, not just nested parentheses. Bare names still match on the value-negative transaction;
  that is expected name-vs-value distinction, not a failed negative value control.
- Overlapping regex-plus-literal selector 780250/780450 applies only one matching group in Rust versus
  two in native for positive. Exact native positive phase-3 trace:
  seed/RESPONSE_HEADERS:X-Salak:salak/RESPONSE_HEADERS:x-salak:feijoa/RESPONSE_HEADERS:X-Salak:salak/RESPONSE_HEADERS:X-Salak:salak/RESPONSE_HEADERS:x-salak:feijoa/RESPONSE_HEADERS:X-Salak:salak
  Rust phase-3 trace:
  seed/RESPONSE_HEADERS:X-Salak:salak/RESPONSE_HEADERS:x-salak:feijoa/RESPONSE_HEADERS:X-Salak:salak
  Do not present this as an ordering-helper regression: identical on the parent.

Public Rust readback distinctions are retained but not claimed paired native observations:
samecase REQUEST_HEADERS readback is [Salak,Feijoa,Sapote]; RESPONSE_HEADERS is input order
[Salak,Sapote,Feijoa]; response regex readback is [Salak,Feijoa].
REQUEST_HEADERS_NAMES host readback returns UnsupportedSelector, while ordinary rule matching above
does support bare REQUEST_HEADERS_NAMES; response bare names readback is available.
No unsupported readback is called a pass. No direct native collection dump or inferred native readback.
normalized.json retains every per-transaction ordered event and raw READ result without field rewriting.
summary.json and message.diff summarize actual observed differences, not assertions of internal equivalence.

## Checks tracked independently
- Build: c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native: success.
- Build/execution: four locked Cargo consumer runs total (main and parent, two configurations each): success (final source).
- Test: cargo test --locked -p modsec --lib header_bridge::tests: 1 passed, 284 filtered.
  This is an owned-result decoder test, NOT forced native exception/fallback testing.
- Clippy, formatting, workspace suite and original deny-based section 2.1 regression: NOT RUN here.
  Assignment restricts this independent comparison to ordinary pass/log scope; no product admission claim.
- No dependency changes. No safety, sanitizer, Miri, failure-path or cross-platform conclusion.

## Isolated reproduction (compile from source only)
Use supplied environment with the installed v3.0.17 pkg-config package and a clean exact Git checkout.
Unpack this archive as /tmp/fruit1098 (it contains no native executable).
cp /tmp/fruit1098/rust.rs crates/modsec/examples/fruit1098.rs
git rev-parse HEAD  # must be bd0a0d9f6f94e3f55f4a9b3f519ec29f74275ee0
CARGO_TARGET_DIR=/tmp/fruit-target-main cargo run --locked -p modsec --example fruit1098 -- /tmp/fruit1098
CARGO_TARGET_DIR=/tmp/fruit-target-main cargo run --locked -p modsec --example fruit1098 -- /tmp/fruit1098/simple
c++ -std=c++17 /tmp/fruit1098/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/fruit1098/native
/tmp/fruit1098/native /tmp/fruit1098
/tmp/fruit1098/native /tmp/fruit1098/simple
git worktree add --detach /tmp/fruitparent 34482c9ce239322e5d5be15df22922aa3a923cb2
cp /tmp/fruit1098/rust.rs /tmp/fruitparent/crates/modsec/examples/fruit1098.rs
(cd /tmp/fruitparent; git rev-parse HEAD; CARGO_TARGET_DIR=/tmp/fruit-target-parent cargo run --locked -p modsec --example fruit1098 -- /tmp/fruit1098)
(cd /tmp/fruitparent; CARGO_TARGET_DIR=/tmp/fruit-target-parent cargo run --locked -p modsec --example fruit1098 -- /tmp/fruit1098/simple)
CARGO_TARGET_DIR=/tmp/fruit-target-main cargo test --locked -p modsec --lib header_bridge::tests

## Limits
Small deterministic 18-pair ordinary synthetic scope on this host/build, not exhaustive equivalence.
No official corpus, random campaign, consumer-specific unsupported outcomes, complete audit/error-log
comparison, advisory revalidation, different platforms, exception/failure handling or Safety assessment.
Initial fixture authoring had syntax mistakes (unquoted equals in setvar, pipe alternatives inside selector);
both were corrected before final paired execution; initial-invalid.conf is retained as development history,
not a conformance result. Final rules are accepted on both clients, with raw success logs retained.
No public fixture access blocker. No imported generic template or original author's fruit inputs reused.

### Durable local evidence
Archive artifact a81e3370-0d9e-40ff-9e05-4b46f9df71ed (SHA-256 177e8e5198958913ce8fd31fbee06a2b0939a23c928eac0bdae41e22a25111ad) retains both final source programs, every shared physical fixture, native and Rust raw outputs, native original stderr, normalized ordered events, parent comparison, lockfile, and build/run logs. The archive contains no executable. Sources are additionally artifacts 5f931bbe-c251-462f-b0d4-ebad2ecffe02 and b4ea2211-6bb5-4a1a-a6ae-3a70d796b12d. Public complete reproduction sources and fixtures follow; these were actually compiled, not proposed tests.

<details><summary>Final rust.rs</summary>

```rust
use modsec::{Engine, Header, Request};
use std::{error::Error, fs};
fn main() -> Result<(), Box<dyn Error>> {
 let root=std::env::args().nth(1).ok_or("fixture root")?;
 let rules=Engine.load(&fs::read_to_string(format!("{root}/rules.conf"))?)?;
 println!("LOAD OK");
 let inputs=fs::read_to_string(format!("{root}/inputs.tsv"))?;
 for line in inputs.lines() {
  let (label,data)=line.split_once('\t').ok_or("row")?;
  let headers:Vec<_>=if data=="-" {vec![]} else {data.split(';').map(|h| {let(n,v)=h.split_once('=').unwrap();Header{name:n.as_bytes(),value:v.as_bytes()}}).collect()};
  let request=Request::with_uri(b"GET",b"/fruit-conformance").with_protocol(b"HTTP/1.1").with_headers(&headers).with_remote_addr(b"127.0.0.1").with_remote_port(b"1234").with_server_addr(b"127.0.0.1").with_server_port(b"80");
  let mut tx=rules.transaction(request);
  println!("CASE {label}");
  println!("PHASE connection {:?}",tx.process_connection()?);
  println!("PHASE 1 {:?}",tx.process_request_headers()?);
  let mut seen=0;
  for m in &tx.messages()[seen..] {println!("MSG {} {} | {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""))} seen=tx.messages().len();
  println!("PHASE 2 {:?}",tx.process_request_body()?);
  tx.attach_response_headers(&headers)?;
  tx.attach_response_status(200)?;
  tx.attach_response_protocol(b"HTTP/1.1")?;
  println!("PHASE 3 {:?}",tx.process_response_headers()?);
  for m in &tx.messages()[seen..] {println!("MSG {} {} | {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""))} seen=tx.messages().len();
  println!("PHASE 4 {:?}",tx.process_response_body()?);
  println!("PHASE 5 {:?}",tx.process_logging()?);
  for m in &tx.messages()[seen..] {println!("MSG {} {} | {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""))}
  for key in [b"REQUEST_HEADERS".as_slice(),b"REQUEST_HEADERS_NAMES",b"RESPONSE_HEADERS",b"RESPONSE_HEADERS_NAMES",b"RESPONSE_HEADERS:/^X-((Salak))$/"] {println!("READ {} {:?}",String::from_utf8_lossy(key),tx.readback(key));}
 }
 Ok(())
}

```
</details>

<details><summary>Final native.cpp</summary>

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::pair<std::string,std::string>> headers(const std::string&s) {
 std::vector<std::pair<std::string,std::string>> v;
 if(s=="-")return v; std::istringstream in(s);std::string h;
 while(std::getline(in,h,';')) {auto i=h.find('=');v.push_back({h.substr(0,i),h.substr(i+1)});}return v;
}
int main(int argc,char**argv) {
 if(argc!=2)return 2; std::string root=argv[1];
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 int loaded=rules.loadFromUri((root+"/rules.conf").c_str());
 std::cout<<"LOAD "<<loaded<<"\n";if(loaded<0){std::cerr<<rules.m_parserError.str();return 2;}
 std::ifstream input(root+"/inputs.tsv");std::string line;
 while(std::getline(input,line)){
  auto i=line.find('\t');auto h=headers(line.substr(i+1));
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"CASE "<<line.substr(0,i)<<"\n";
  std::cout<<"PHASE connection "<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
  std::cout<<"URI "<<tx.processURI("/fruit-conformance","GET","1.1")<<"\n";
  for(auto &p:h)tx.addRequestHeader(p.first,p.second);
  size_t seen=0;
  auto messages=[&](){size_t n=0;for(const auto&m:tx.m_rulesMessages){if(n++>=seen)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" | "<<m.m_data<<"\n";}seen=tx.m_rulesMessages.size();};
  std::cout<<"PHASE 1 "<<tx.processRequestHeaders()<<"\n";messages();
  std::cout<<"PHASE 2 "<<tx.processRequestBody()<<"\n";messages();
  for(auto &p:h)tx.addResponseHeader(p.first,p.second);
  std::cout<<"PHASE 3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";messages();
  std::cout<<"PHASE 4 "<<tx.processResponseBody()<<"\n";messages();
  std::cout<<"PHASE 5 "<<tx.processLogging()<<"\n";messages();
 }
}

```
</details>

<details><summary>Final rules.conf</summary>

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess On
SecRule REQUEST_METHOD "@streq GET" "id:780001,phase:1,pass,log,msg:'method-control',logdata:'%{REQUEST_URI}|%{REQUEST_METHOD}'"
SecAction "id:780200,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS "@rx ^(salak|sapote|feijoa)$" "id:780201,phase:1,t:lowercase,pass,log,msg:'select-1-0',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780240,phase:1,pass,log,msg:'effects-1-0',logdata:'%{tx.trace}'"
SecAction "id:780202,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS_NAMES "@rx ^x-(salak|sapote)$" "id:780203,phase:1,t:lowercase,pass,log,msg:'select-1-1',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780242,phase:1,pass,log,msg:'effects-1-1',logdata:'%{tx.trace}'"
SecAction "id:780204,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS:/^X-((Salak))$/ "@rx ^(salak|sapote|feijoa)$" "id:780205,phase:1,t:lowercase,pass,log,msg:'select-1-2',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780244,phase:1,pass,log,msg:'effects-1-2',logdata:'%{tx.trace}'"
SecAction "id:780206,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS_NAMES:/^X-((Salak))$/ "@rx ^x-(salak|sapote)$" "id:780207,phase:1,t:lowercase,pass,log,msg:'select-1-3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780246,phase:1,pass,log,msg:'effects-1-3',logdata:'%{tx.trace}'"
SecAction "id:780208,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS:X-Salak "@rx ^(salak|sapote|feijoa)$" "id:780209,phase:1,t:lowercase,pass,log,msg:'select-1-4',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780248,phase:1,pass,log,msg:'effects-1-4',logdata:'%{tx.trace}'"
SecAction "id:780210,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS:/^X-((Salak))$/|REQUEST_HEADERS:X-Salak "@rx ^(salak|sapote|feijoa)$" "id:780211,phase:1,t:lowercase,pass,log,msg:'select-1-5',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780250,phase:1,pass,log,msg:'effects-1-5',logdata:'%{tx.trace}'"
SecAction "id:780212,phase:1,pass,nolog,setvar:tx.trace=seed"
SecRule REQUEST_HEADERS:X-Lychee "@rx ^(salak|sapote|feijoa)$" "id:780213,phase:1,t:lowercase,pass,log,msg:'select-1-6',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780252,phase:1,pass,log,msg:'effects-1-6',logdata:'%{tx.trace}'"
SecAction "id:780400,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS "@rx ^(salak|sapote|feijoa)$" "id:780401,phase:3,t:lowercase,pass,log,msg:'select-3-0',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780440,phase:3,pass,log,msg:'effects-3-0',logdata:'%{tx.trace}'"
SecAction "id:780402,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS_NAMES "@rx ^x-(salak|sapote)$" "id:780403,phase:3,t:lowercase,pass,log,msg:'select-3-1',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780442,phase:3,pass,log,msg:'effects-3-1',logdata:'%{tx.trace}'"
SecAction "id:780404,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS:/^X-((Salak))$/ "@rx ^(salak|sapote|feijoa)$" "id:780405,phase:3,t:lowercase,pass,log,msg:'select-3-2',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780444,phase:3,pass,log,msg:'effects-3-2',logdata:'%{tx.trace}'"
SecAction "id:780406,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS_NAMES:/^X-((Salak))$/ "@rx ^x-(salak|sapote)$" "id:780407,phase:3,t:lowercase,pass,log,msg:'select-3-3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780446,phase:3,pass,log,msg:'effects-3-3',logdata:'%{tx.trace}'"
SecAction "id:780408,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS:X-Salak "@rx ^(salak|sapote|feijoa)$" "id:780409,phase:3,t:lowercase,pass,log,msg:'select-3-4',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780448,phase:3,pass,log,msg:'effects-3-4',logdata:'%{tx.trace}'"
SecAction "id:780410,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS:/^X-((Salak))$/|RESPONSE_HEADERS:X-Salak "@rx ^(salak|sapote|feijoa)$" "id:780411,phase:3,t:lowercase,pass,log,msg:'select-3-5',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780450,phase:3,pass,log,msg:'effects-3-5',logdata:'%{tx.trace}'"
SecAction "id:780412,phase:3,pass,nolog,setvar:tx.trace=seed"
SecRule RESPONSE_HEADERS:X-Lychee "@rx ^(salak|sapote|feijoa)$" "id:780413,phase:3,t:lowercase,pass,log,msg:'select-3-6',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:780452,phase:3,pass,log,msg:'effects-3-6',logdata:'%{tx.trace}'"

```
</details>

<details><summary>Final inputs.tsv</summary>

```text
positive	X-Salak=SaLaK;X-Sapote=Sapote;x-salak=Feijoa;X-Salak=SaLaK
reverse	X-Salak=SaLaK;x-salak=Feijoa;X-Sapote=Sapote;X-Salak=SaLaK
negative	X-Salak=Mango;X-Sapote=Guava
absent	-
fresh	X-Sapote=Feijoa
asymmetric	X-Salak=Salak;X-Sapote=Sapote;x-salak=Feijoa
asymmetric-reverse	x-salak=Feijoa;X-Sapote=Sapote;X-Salak=Salak
samecase	X-Salak=Salak;X-Sapote=Sapote;X-Salak=Feijoa
samecase-reverse	X-Salak=Feijoa;X-Sapote=Sapote;X-Salak=Salak

```
</details>

The flat shared configuration is the exact rules.conf above with every selector ((Salak)) replaced by Salak; both clients read the same simple/rules.conf physical file, not separately generated client configurations.



<!-- kon-swarm:eb76a83ae742247d824dea1e5be0c00f0607855ce44cab8bf648f6ce2ef30f77 -->