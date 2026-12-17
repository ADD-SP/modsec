## Independent executed comparison: merged #1107 on fixed integrated main

**Conclusion:** the original missing single request name-pattern behavior is fixed in the tested scope. Adjacent compatibility gaps remain; this is **not acceptance, a merge decision, or §6.4 Safety evidence**.

### Revision, reference and execution
I independently located `request_fields::header_name_selectors` (`request_header_cookie_suites/header_name_selectors.rs`) and inspected a checked-in native source example before writing and compiling these two new public-API consumers. No archived executable/template was run and no tracked product source changed.

Actual primary and scratch `git rev-parse HEAD`: **4b6b4aca75ef15dcb07c9f17d38714fdceebdb67**. Verified merged PR head: **e8a5e11bace41a527033729330d3c7844aec34c5**, owned by T-2307. Main's immediate pre-#1107 parent **5999439bb1d38ace61d25742069b60f206eac375** was also checked out and independently source-compiled with the identical Rust client. It already contains #1105 and #1137. Ancestry assertions for #1098, #1105, #1137 and #1107 are retained. This is not an inference from GitHub's moving base field.

Reference: installed supplied public **ModSecurity v3.0.17 (Linux)**; pkg-config 3.0.17, /usr/local, actual linked /usr/local/lib/libmodsecurity.so.3. Supplied source-tar SHA-256 matches `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Native g++ 14.2.0 C++17; installed build CFLAGS/CXXFLAGS -O1 -g0, linked XML2/PCRE2/YAJL recorded. Rustc 1.100.1, Cargo 1.100.1; repository Cargo.lock and inherited normal Cargo settings, **--locked**, no offline dependency resolution or RUSTFLAGS replacement. No dependency changes or production libmodsecurity linkage.

### Identical physical fixtures and lifecycle
For every configuration BOTH clients read the **same physical rules.conf and inputs.tsv** under one absolute directory; no separate rule generation by either client. Final sources and all shared bytes are retained. Each endpoint loads one ruleset per configuration and reuses it for ordered fresh transactions.
- Historical nested and flat: exact public fenced rules/inputs from [#1098 comment 7802548330](https://github.com/ADD-SP/modsec/pull/1098#issuecomment-7802548330); extraction verified byte-for-byte against that public body, not a private historical artifact. Flat differs only by `((Salak)) -> Salak`. Nine rows in the public order.
- New fresh and reduced count-control: five rows, positive / reverse / value-negative / absent / fresh, using new X-Fruit-Pomelo, X-Fruit-Quince and X-Fruit-Other labels and Pomelo/Kumquat/Yuzu values, different from author regression inputs.

All clients: GET /fruit-conformance HTTP/1.1, synthetic loopback endpoints 127.0.0.1:1234 -> 127.0.0.1:80; identical row headers in identical order for request AND response; empty unsupplied request/response bodies; connection -> URI/request headers -> request body -> response headers(200, HTTP/1.1) -> response body -> logging. Rust attaches its request in the constructor; native `processURI(uri, method, version)` uses that verified order. Native prints URI return 1; both actually log the known-answer method/URI control. Response 200 is supplied input, not a claimed intervention observation.

Native loads actually returned 43 / 43 / 35 / 5 for historical / flat / fresh / count-control; Rust load succeeded for each. All executed native connection/phase calls return 1 and Rust calls return Continue. These integers are **not** treated as intervention/status outcomes. Rule IDs, retained msg/data, ordering and later rule-observed TX values come from actual `tx.messages()` and public `m_rulesMessages`, not inferred native values.

### Original issue: observed repaired behavior
For **all 18 historical transactions**, ordered selected request messages/effects for 780205/780244 and 780207/780246 match native, including nested/flat, spelling/case, repeated and reversed values, no value match, absent, and fresh controls. Their pre-#1107 parent differs in the seven relevant rows per configuration; absent/fresh controls agree before and after.

For example, historical samecase now retains the native final request value and applies BOTH ordered effects; the 780244 snapshot on both is:
`seed/REQUEST_HEADERS:X-Salak:salak/REQUEST_HEADERS:X-Salak:feijoa`.
A negative **value** does not make a header-name rule negative: 780207 can still match the name. Its native/Rust result was compared separately, not silently classified as a failed control.

Full historical message streams are only equal for negative, absent and fresh (3/9 per configuration); other differences below remain. Equal message counts alone are not compatibility.

### New discriminating observations
Fresh positive headers (full exact file below) include case/repeated Pomelo labels, an excluded Quince label and an excluded Other label.
- Request pattern 881011: BOTH retain `REQUEST_HEADERS:X-Fruit-Pomelo=yuzu`; 881012 shows effects in physical selected order **pomelo, kumquat, yuzu**, preserving original name spelling, and later last identity `REQUEST_HEADERS:X-Fruit-Pomelo:yuzu`.
- Literal keyed control 881031/881032 on BOTH instead replays **yuzu, kumquat, pomelo**, retaining `...=pomelo`. The clients therefore distinguish selective pattern from literal processing rather than hiding order with an unordered comparison.
- Pattern names 881021/881022 apply each selected physical name once, retaining one rule message, preserve name spelling, and agree. Excluded Quince/Other do not enter that pattern's trace.
- Fresh value-negative row: no 881011, 881012 is `seed|last=none` on BOTH, but the ordinary name pattern still matches the existing Pomelo name. Absent/fresh controls agree and do not leak the preceding transaction's values.
- Scalar/plural metadata 881060 on BOTH is `X-Fruit-Pomelo|REQUEST_HEADERS_NAMES:X-Fruit-Pomelo|X-Fruit-Pomelo`, whereas **later** 881061 is `REQUEST_HEADERS_NAMES:X-Fruit-Other:X-Fruit-Other`. Response counterparts 881120/881121 agree too. Retained scalar/plural text is not conflated with later TX identity or candidate effect order. These observations exercise public consumers of the integrated typed projection; they do not expose its internal status or validate its failure paths.

### Actionable remaining differences (not new #1107 regressions)
1. **Request pattern counts:** fresh 881050/881051 log Rust **0**, native **3** on positive/reverse; Rust **0**, native **1** on value-negative. Header count is independent of value matching. Reduced count-control 882001/882003 reproduces it while the literal keyed counts 882002/882004 are **3 on BOTH** (1 on BOTH for value-negative). Absent/fresh counts are 0 on BOTH. Response pattern counts 881110/881111 are 3/3 (1/1 for negative). The source-compiled immediate parent already has the request pattern-count mismatch. This needs a separate ordinary count-selector fix/regression; the present single-positive-selector increment does not close it.
2. **Response retained regex metadata remains distinct from effects:** fresh positive 881071 Rust `RESPONSE_HEADERS:X-Fruit-Pomelo=pomelo`, native `...=yuzu`; reverse flips those retained values. Yet 881072 trace and later last identity agree, ending in yuzu for positive. Historical samecase 780405 similarly retains Rust salak/native feijoa while 780444 effects agree. Parent reproduces these differences. This is the already public response-retained metadata family, not evidence that effect order is reversed.
3. **Mixed regex+literal effects:** historical 780250 and 780450 still omit native's extra selected group replay in matching rows. E.g. positive native 780250 repeats the selected three-header group twice, Rust once. Parent reproduces it. The full original configuration intentionally retains this public known control; it is outside #1107's single-selector scope.

Fresh retained-message totals are 25/25 positive and reverse, 21/21 negative, 15/15 absent, 17/17 fresh. Nevertheless complete fresh message parity is only 2/5 (absent/fresh), due to counts/response metadata above. Exhaustive per-transaction differences with rule IDs and phases are archived; no difference is hidden by the summaries.

An early **benign exploratory** unquoted selector containing `Pomelo|Quince` loaded in Rust but native rejected it as target syntax. Its rule bytes and raw outputs are preserved separately as exploration-rejected; it is **excluded** from successful-load execution comparisons. Final selective configurations have no pipe in the name selector. The first Rust historical harness attempt also stopped on a trailing blank line; both final clients explicitly ignore empty input rows and every reported final pair was rerun. No unavailable observation is counted as passing.

### Checks (tracked separately)
At exact integrated main:
- Build/execution: C++ source compile `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` and `cargo run --locked -p modsec --example independent1107 -- <shared-directory>` succeeded; final 28 paired transactions across four configurations executed. Additional parent source runs cover the original 23 transactions.
- `cargo test --locked -p modsec --test request_fields header_name_selectors`: **15 passed**, 132 filtered.
- Relevant #1105 interactions: individually selected `bare_argument_name_effects_replay_each_successful_physical_field_once` and `literal_argument_name_selector_retains_first_physical_spelling` in request_fields: **1 passed each**, 146 filtered.
- Existing exact §2.1 `cargo test --locked -p modsec --test phase1 three_independent_transactions`: **1 passed**, 101 filtered; source verified GET /example, POST /example ID1001/403, GET /example. This is an existing local Rust regression, not a new paired intervention experiment.
- Clippy, formatting, workspace tests, coverage, cold-cache clean build: **not run for this scratch-only study**. Tests above actually ran; no all-workspace/acceptance claim.

### Evidence, reproduction and limitations
Archive contains BOTH final executable source files (not binaries), all shared fixtures, Cargo.lock, exact origin/configuration/hashes, public-byte extraction verification, source-build/run logs, original native stderr, complete raw outcomes, ordered normalized JSON by case+phase+rule, exhaustive differences and source-compiled parent observations. Stable transaction labels are the normalization identity; message order, spellings and data are unchanged. Native random log unique IDs remain untouched in raw stderr; no two transactions are collapsed. Native process-result integers are preserved, not normalized into Rust outcomes.

Clean isolated reproduction in the supplied kon-modsec:swarm-v2 environment, from repository containing the pinned object, after extracting the evidence directory:
```sh
git worktree add --detach /tmp/repro1107 4b6b4aca75ef15dcb07c9f17d38714fdceebdb67
cd /tmp/repro1107
test "$(git rev-parse HEAD)" = 4b6b4aca75ef15dcb07c9f17d38714fdceebdb67
# E is the absolute extracted probe1107 directory; keep ONE fixture copy for both clients.
cp "$E/rust.rs" crates/modsec/examples/independent1107.rs
g++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/native1107
for c in historical historical-flat fresh count-control; do
  cargo run --locked -p modsec --example independent1107 -- "$E/$c" >"/tmp/$c.rust.out"
  /tmp/native1107 "$E/$c" >"/tmp/$c.native.out" 2>"/tmp/$c.native.err"
done
```
This is a clean source checkout reproduction command, not a claim that shared compiler caches were disabled in the executed scratch environment. Only allowlisted versions/build flags/paths were collected, never a full environment dump.

No private/unsafe/bridge calls, foreign malformed inputs, failure induction, instrumentation, intervention calls, credential/user headers, policy/security testing, live traffic or production changes. Audit-log configuration/content, native intervention state, arbitrary header bytes/large sizes, chains, multiMatch, negation, and general syntax coverage were not assessed. #1137 is included by ancestry only; RESOURCE semantics are not independently covered here. #1105 interaction coverage is the named local tests and observed header effect scheduler behavior, not complete argument conformance. The supplied native library was used as-is, not rebuilt; runtime/version, linkage and supplied source archive hash do not independently prove binary-to-source correspondence. Dedicated safety evidence, native internals and universal compatibility cannot be inferred from this finite public consumer comparison.

<details><summary>Final independent Rust source</summary>

```rust
use modsec::{Engine,Header,Request};
use std::{fs,error::Error};
fn main()->Result<(),Box<dyn Error>>{
 let dir=std::env::args().nth(1).ok_or("directory")?;
 let rules=Engine.load(&fs::read_to_string(format!("{dir}/rules.conf"))?)?;
 println!("LOAD OK");
 let input=fs::read_to_string(format!("{dir}/inputs.tsv"))?;
 for row in input.lines().filter(|row|!row.is_empty()){
  let (label,fields)=row.split_once('\t').ok_or("tab")?;
  let headers:Vec<_>=if fields=="-"{Vec::new()}else{fields.split(';').map(|p|{let(n,v)=p.split_once('=').unwrap();Header{name:n.as_bytes(),value:v.as_bytes()}}).collect()};
  let request=Request::with_uri(b"GET",b"/fruit-conformance").with_protocol(b"HTTP/1.1").with_headers(&headers).with_remote_addr(b"127.0.0.1").with_remote_port(b"1234").with_server_addr(b"127.0.0.1").with_server_port(b"80");
  let mut tx=rules.transaction(request);
  println!("CASE {label}");
  println!("PHASE connection {:?}",tx.process_connection()?);
  let mut seen=0;
  for phase in 1..=5{
   let result=match phase{
    1=>tx.process_request_headers()?,
    2=>tx.process_request_body()?,
    3=>{tx.attach_response_headers(&headers)?;tx.attach_response_status(200)?;tx.attach_response_protocol(b"HTTP/1.1")?;tx.process_response_headers()?},
    4=>tx.process_response_body()?,
    _=>tx.process_logging()?
   };
   println!("PHASE {phase} {result:?}");
   for m in &tx.messages()[seen..]{println!("MSG {} {} | {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
   seen=tx.messages().len();
  }
  for key in ["trace","last","count"]{println!("TX {key} {:?}",tx.tx_get(key)?);}
 }
 Ok(())
}

```
</details>
<details><summary>Final independent C++ source</summary>

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <sstream>
#include <vector>
int main(int argc,char**argv){
 if(argc!=2)return 2;
 std::string root=argv[1];
 modsecurity::ModSecurity ms;
 modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 int loaded=rules.loadFromUri((root+"/rules.conf").c_str());
 std::cout<<"LOAD "<<loaded<<"\n";
 if(loaded<0){std::cerr<<rules.getParserError();return 3;}
 std::ifstream in(root+"/inputs.tsv");std::string row;
 while(std::getline(in,row)){
  if(row.empty())continue;
  auto tab=row.find('\t');std::string fields=row.substr(tab+1);
  std::vector<std::pair<std::string,std::string>> h;
  if(fields!="-"){std::istringstream stream(fields);std::string field;
   while(std::getline(stream,field,';')){auto eq=field.find('=');h.emplace_back(field.substr(0,eq),field.substr(eq+1));}}
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  std::cout<<"CASE "<<row.substr(0,tab)<<"\n";
  std::cout<<"PHASE connection "<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
  std::cout<<"URI "<<tx.processURI("/fruit-conformance","GET","1.1")<<"\n";
  for(const auto&p:h)tx.addRequestHeader(p.first,p.second);
  size_t seen=0;
  for(int phase=1;phase<=5;++phase){
   int result=0;
   switch(phase){
    case 1:result=tx.processRequestHeaders();break;
    case 2:result=tx.processRequestBody();break;
    case 3:for(const auto&p:h)tx.addResponseHeader(p.first,p.second);result=tx.processResponseHeaders(200,"HTTP/1.1");break;
    case 4:result=tx.processResponseBody();break;
    case 5:result=tx.processLogging();break;
   }
   std::cout<<"PHASE "<<phase<<" "<<result<<"\n";
   size_t index=0;
   for(const auto&m:tx.m_rulesMessages){if(index++>=seen)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" | "<<m.m_data<<"\n";}
   seen=tx.m_rulesMessages.size();
  }
 }
}

```
</details>
<details><summary>Final new shared rules.conf</summary>

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess On
SecRule REQUEST_METHOD "@streq GET" "id:881001,phase:1,pass,log,msg:'method',logdata:'%{REQUEST_URI}|%{REQUEST_METHOD}'"
SecAction "id:881010,phase:1,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule REQUEST_HEADERS:/^X-Fruit-((Pomelo))$/ "@rx ^(pomelo|quince|kumquat|yuzu)$" "id:881011,phase:1,t:lowercase,pass,log,msg:'pattern-value',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881012,phase:1,pass,log,msg:'later-pattern-value',logdata:'%{tx.trace}|last=%{tx.last}'"
SecAction "id:881020,phase:1,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule REQUEST_HEADERS_NAMES:/^X-Fruit-((Pomelo))$/ "@rx ^x-fruit-(pomelo|quince)$" "id:881021,phase:1,t:lowercase,pass,log,msg:'pattern-name',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881022,phase:1,pass,log,msg:'later-pattern-name',logdata:'%{tx.trace}|last=%{tx.last}'"
SecAction "id:881030,phase:1,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule REQUEST_HEADERS:x-fruit-pomelo "@rx ^(pomelo|quince|kumquat|yuzu)$" "id:881031,phase:1,t:lowercase,pass,log,msg:'keyed',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881032,phase:1,pass,log,msg:'later-keyed',logdata:'%{tx.trace}|last=%{tx.last}'"
SecAction "id:881040,phase:1,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule REQUEST_HEADERS_NAMES "@rx ^x-fruit-(pomelo|quince)$" "id:881041,phase:1,t:lowercase,pass,log,msg:'bare-name',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881042,phase:1,pass,log,msg:'later-bare-name',logdata:'%{tx.trace}|last=%{tx.last}'"
SecRule &REQUEST_HEADERS:/^X-Fruit-((Pomelo))$/ "@ge 0" "id:881050,phase:1,pass,log,msg:'count-values',logdata:'%{MATCHED_VAR}'"
SecRule &REQUEST_HEADERS_NAMES:/^X-Fruit-((Pomelo))$/ "@ge 0" "id:881051,phase:1,pass,log,msg:'count-names',logdata:'%{MATCHED_VAR}'"
SecRule REQUEST_HEADERS:X-Fruit-Missing "@rx .+" "id:881052,phase:1,pass,log,msg:'missing'"
SecRule REQUEST_HEADERS_NAMES "@rx ^X-Fruit-" "id:881060,phase:1,pass,log,msg:'scalar-plural',logdata:'%{REQUEST_HEADERS_NAMES}|%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}',setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881061,phase:1,pass,log,msg:'later-plural',logdata:'%{tx.last}'"
SecAction "id:881070,phase:3,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule RESPONSE_HEADERS:/^X-Fruit-((Pomelo))$/ "@rx ^(pomelo|quince|kumquat|yuzu)$" "id:881071,phase:3,t:lowercase,pass,log,msg:'pattern-value',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881072,phase:3,pass,log,msg:'later-pattern-value',logdata:'%{tx.trace}|last=%{tx.last}'"
SecAction "id:881080,phase:3,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule RESPONSE_HEADERS_NAMES:/^X-Fruit-((Pomelo))$/ "@rx ^x-fruit-(pomelo|quince)$" "id:881081,phase:3,t:lowercase,pass,log,msg:'pattern-name',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881082,phase:3,pass,log,msg:'later-pattern-name',logdata:'%{tx.trace}|last=%{tx.last}'"
SecAction "id:881090,phase:3,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule RESPONSE_HEADERS:x-fruit-pomelo "@rx ^(pomelo|quince|kumquat|yuzu)$" "id:881091,phase:3,t:lowercase,pass,log,msg:'keyed',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881092,phase:3,pass,log,msg:'later-keyed',logdata:'%{tx.trace}|last=%{tx.last}'"
SecAction "id:881100,phase:3,pass,nolog,setvar:tx.trace=seed,setvar:tx.last=none"
SecRule RESPONSE_HEADERS_NAMES "@rx ^x-fruit-(pomelo|quince)$" "id:881101,phase:3,t:lowercase,pass,log,msg:'bare-name',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR},setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881102,phase:3,pass,log,msg:'later-bare-name',logdata:'%{tx.trace}|last=%{tx.last}'"
SecRule &RESPONSE_HEADERS:/^X-Fruit-((Pomelo))$/ "@ge 0" "id:881110,phase:3,pass,log,msg:'count-values',logdata:'%{MATCHED_VAR}'"
SecRule &RESPONSE_HEADERS_NAMES:/^X-Fruit-((Pomelo))$/ "@ge 0" "id:881111,phase:3,pass,log,msg:'count-names',logdata:'%{MATCHED_VAR}'"
SecRule RESPONSE_HEADERS:X-Fruit-Missing "@rx .+" "id:881112,phase:3,pass,log,msg:'missing'"
SecRule RESPONSE_HEADERS_NAMES "@rx ^X-Fruit-" "id:881120,phase:3,pass,log,msg:'scalar-plural',logdata:'%{RESPONSE_HEADERS_NAMES}|%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}',setvar:tx.last=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecAction "id:881121,phase:3,pass,log,msg:'later-plural',logdata:'%{tx.last}'"

```
</details>
<details><summary>Final new shared inputs.tsv (also used by count-control)</summary>

```text
positive	X-Fruit-Pomelo=PoMeLo;X-Fruit-Quince=QUINCE;x-fruit-pomelo=KUMQUAT;X-Fruit-Pomelo=YUZU;X-Fruit-Other=Pomelo
reverse	X-Fruit-Pomelo=YUZU;x-fruit-pomelo=KUMQUAT;X-Fruit-Quince=QUINCE;X-Fruit-Pomelo=PoMeLo;X-Fruit-Other=Pomelo
negative	X-Fruit-Pomelo=melon;X-Fruit-Quince=apricot;X-Fruit-Other=Pomelo
absent	-
fresh	X-Fruit-Other=YUZU

```
</details>
<details><summary>Reduced shared count-control/rules.conf</summary>

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:882000,phase:1,pass,log,msg:'control',logdata:'%{REQUEST_URI}|%{REQUEST_METHOD}'"
SecRule &REQUEST_HEADERS:/^X-Fruit-((Pomelo))$/ "@ge 0" "id:882001,phase:1,pass,log,msg:'pattern-value-count',logdata:'%{MATCHED_VAR}'"
SecRule &REQUEST_HEADERS:x-fruit-pomelo "@ge 0" "id:882002,phase:1,pass,log,msg:'keyed-value-count',logdata:'%{MATCHED_VAR}'"
SecRule &REQUEST_HEADERS_NAMES:/^X-Fruit-((Pomelo))$/ "@ge 0" "id:882003,phase:1,pass,log,msg:'pattern-name-count',logdata:'%{MATCHED_VAR}'"
SecRule &REQUEST_HEADERS_NAMES:x-fruit-pomelo "@ge 0" "id:882004,phase:1,pass,log,msg:'keyed-name-count',logdata:'%{MATCHED_VAR}'"

```
</details>


**Durable evidence:** complete source-only archive artifact `8a58afb5-f30a-4a54-b664-e3ac140ac3f1`, SHA-256 `413f9f0810ee9f1c8f33b8fbbb0f5e132a4057ee5c6e03693652307034816080` (67659 bytes). Final report artifact `d8222f31-c318-4ecc-89a3-4f2de6dd844d`. Standalone source artifacts: Rust `695d215d-93fe-417d-9923-3b6f8a1629ec`; C++ `07080e2b-d5d4-42e0-a47e-6dc8ab07e2e6`. Initial raw evidence was saved in the same turn before further analysis as `ce26aa84-89b6-4401-ad76-2a292f0ad842`.


<!-- kon-swarm:bb514c913b27cf6455daee29aaf6f8eaa267a08b12917ca4aefd2ecf4dae5e3f -->