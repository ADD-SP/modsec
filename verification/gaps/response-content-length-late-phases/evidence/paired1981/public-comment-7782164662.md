## Independent fixed-main paired comparison of #974 — A/B improvements observed, selected-absent P5 length still differs

Actual product checkout: **1d76d01942bf768e122857a8075c435b34ad22f2**, verified by `git rev-parse HEAD` in both primary and fresh detached scratch worktree. Merged PR head verified with `read_pr`: **fc95a105a8066600d64d3fe5cf20ffc78f67eb09**, ancestor of that checkout. This is newly executed integrated-main evidence, not execution at the PR head, not a review/merge decision and not final acceptance. Prior comparison endpoint was 4d1588afae27ff8d2f48e9d839415767a9a69a38; no old execution is represented as covering this endpoint.

### Observed results and actionable counterexample

Both clients below were written for this assignment, compiled from source, and run with the **same physical configuration and TSV files**. No engine edits, wrappers around the reference, instrumentation or network requests. Installed unmodified reference reports ModSecurity v3.0.17. First located the new `response_content_length.rs` target, original minimal configurations, and checked-in `ordinary-tx-transform-control.cpp` public native example.

- **A, selected absent P4 direct zero:** repaired in these observations. Both original `minimal.conf` and new selected fixture emit direct-zero rule 984321 / 987505 for absent and explicit-empty.
- **B, unavailable P5 macro:** repaired in these observations. All 10 access-Off rows and all 4 access-On missing/unselected-MIME rows agree, with length macro empty. Original `minimal-disabled.conf` agrees for absent, explicit-empty and unselected absent.
- **Remaining adjacent observable mismatch: selected absent P5 length.** In original `minimal.conf`, absent selected `text/plain` emits native `984322 macro DATA len=[0]`, Rust `984322 macro DATA len=[]`, although BOTH now emit P4 direct zero. A separate process with just that one row (`isolated.tsv`) reproduces it. Explicit-empty and unselected controls agree.
- New ordinary fruit variant independently confirms this is not just wording in the original fixture: selected absent 200 and fresh absent 204 both emit native P5 direct-zero rule **987509** and final message/data length **0**. Rust omits 987509 and expands length empty in BOTH message and logdata. The actual empty response label and TX label agree: **987504 empty / label=[empty]**, so equal body labels must not hide differing scalar length.
- New positive `apricot` (7 bytes, declared length 99) emits 987503 apricot, 987506 seven4, 987508 label-apricot and final body/label apricot, len=7 on BOTH. New negative `nectarine` (9 bytes, declared length 7) emits nine4 and final body nectarine, len=9, no apricot/route/TX labels on BOTH. Fresh absent following these transactions has empty label, not stale apricot.
- Entire ordered message/status vectors: **selected 8/10 equal; disabled 10/10; original minimal 2/3; original minimal-disabled 3/3**. The isolated 1-row reproduction also differs. Counts are finite targeted observations, not random coverage.
- All actually observed native P1–P5 returns are 1, Rust results Ok(Continue); actual native status and Rust status are 200/204 as supplied. Native connection/URI/appends return 1. These return integers alone are NOT outcome evidence: rule IDs, messages, data and ordering are compared below. No intervention API was called.
- Rust host body attachment absence vs explicit-empty is separately asserted by the Rust program, not claimed as a paired native pointer/ownership result. Native retained messages are read from public `m_rulesMessages` with installed `rule_message.h`. No internal state is inferred.

This keeps RESPONSE-CONTENT-LENGTH-001 A and B distinct and leaves the selected-absent phase-five scope unresolved. It does not establish when the residual difference was introduced. Recommended regression: original selected-absent minimal fixture must retain P4 zero **and** P5 zero, alongside explicit-empty and unavailable controls. No product change is proposed here.

### Build/test accounting and source provenance

- Fresh detached scratch worktree of exact main above, initially clean; only uncommitted temporary Rust example added. Primary checkout remains clean.
- Native build: `g++ -std=c++17 paired.cpp $(pkg-config --cflags --libs modsecurity) -o paired-native`, succeeded.
- Rust build/run: `cargo run --locked -p modsec --example paired1975 -- CONFIG TSV`, succeeded for every final fixture; normal locked online-capable Cargo, not offline.
- Targeted tests separately: `RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test response_content_length --test response_body_submission`: **4 + 12 passed**, zero failed/ignored/filtered. These passing tests do not cover the selected-absent P5 counterexample above.
- Clippy, formatting, workspace-wide tests and official suites: not rerun for this narrow read-only comparison; no independent claim for those checks.
- No dependency updates, FFI product changes or unsafe changes. Optional component build flags, tools and allowed build paths are below. Source tar SHA matches Appendix A. No new advisory/license admission decision applies.
- Initial newly authored empty-match fixture used unsupported `@streq `; Rust rejected it before execution. Corrected to ordinary `@rx ^$` before ALL final paired runs. This drafting error is not counted as a reliable compatibility case. Raw initial error is retained in the durable archive.
- Original minimal files copied byte-for-byte from `verification/gaps/response-content-length-late-phases/` in this checkout; provenance is public #969 comment 7781595677 and #974. New shared fixtures, TSVs and both clients are printed below. No source/fixture access limitation.
- Optional components and full official native self-tests were not independently exercised. Only observed local synthetic behavior here is claimed.

### Clean reproduction and normalization

Check out exact product SHA in a fresh worktree. Put the sources/configurations/TSVs below in an absolute directory D. Copy `paired.rs` to `crates/modsec/examples/paired1975.rs` (temporary, uncommitted). Compile C++ as above from source; never run an archived executable. From product root:

```sh
g++ -std=c++17 "$D/paired.cpp" $(pkg-config --cflags --libs modsecurity) -o "$D/paired-native"
for config in selected disabled minimal minimal-disabled; do
  cases=cases
  case "$config" in minimal*) cases=minimal;; esac
  "$D/paired-native" "$D/$config.conf" "$D/$cases.tsv"
  cargo run --locked -p modsec --example paired1975 -- "$D/$config.conf" "$D/$cases.tsv"
done
"$D/paired-native" "$D/minimal.conf" "$D/isolated.tsv"
cargo run --locked -p modsec --example paired1975 -- "$D/minimal.conf" "$D/isolated.tsv"
```

TSV columns: case identity, URI, MIME, declared length, response status, absent/present, exact body bytes. Empty final field means zero bytes; absent skips submission entirely, present submits even zero bytes. `-` omits a header. Both clients use GET, HTTP/1.1, Host produce.invalid, loopback endpoints 32000/80; native processURI uses **URI, method, version**, with method and URI rules as known-answer controls. No request body submitted. Exact ordered calls: connection/context, URI/request headers, P1, P2, attach response headers/status/protocol, P3, optional single append/submit, P4, P5, retained messages/status. One shared ruleset per configuration/process; fresh transaction per row in listed order; no persistence directives. Single-row rerun uses fresh engine/rules/transaction.

Normalization keeps each CASE identity and exact ordered MSG lines including ID/message/logdata plus actual STATUS; drops only version/load presentation, different API phase-return spellings and Rust-only views. No message reordering, ID substitution or output-based expected-value synthesis. All normalized outcomes and raw data are archived; raw outcomes printed below permit independent comparison.

Immediate source/fixture/raw artifact: b427143e-6a25-4853-b7da-d25ac9fcb7a4 (SHA256 83a215d1f848ba6120780b0894a5a576a4306afae7da26aa5694c1590f528aca). Complete final archive/report artifact IDs will be reported to the Driver. Public source and raw data follow, so reproduction does not depend on private artifact access.

### origin.txt

```text
PRODUCT
1d76d01942bf768e122857a8075c435b34ad22f2
?? crates/modsec/examples/paired1975.rs
VERSIONS
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
g++ (Debian 14.2.0-19) 14.2.0
3.0.17
-I/usr/local/include 
-lmodsecurity 
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz
NATIVE BUILD FEATURES
```

### native-features.txt

```text
#define MSC_WITH_CURL 1
```

### paired.rs

```text
use modsec::{Engine,Header,Request};
fn main() {
 let a:Vec<_>=std::env::args().collect();
 let rules=Engine.load(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
 println!("LOAD accepted");
 let cases=std::fs::read_to_string(&a[2]).unwrap();
 for l in cases.lines() {
 let c:Vec<_>=l.split('\t').collect(); assert_eq!(c.len(),7);
 println!("CASE {}",c[0]);
 let rq=[Header{name:b"Host",value:b"produce.invalid"}];
 let mut rh=Vec::new();
 if c[2]!="-" {rh.push(Header{name:b"Content-Type",value:c[2].as_bytes()});}
 if c[3]!="-" {rh.push(Header{name:b"Content-Length",value:c[3].as_bytes()});}
 let mut t=rules.transaction(Request::with_uri(b"GET",c[1].as_bytes()).with_headers(&rq).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"32000").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
 println!("P1 {:?}\nP2 {:?}",t.process_request_headers(),t.process_request_body());
 t.attach_response_headers(&rh).unwrap();
 t.attach_response_status(c[4].parse().unwrap()).unwrap();
 t.attach_response_protocol(b"HTTP/1.1").unwrap();
 println!("P3 {:?}",t.process_response_headers());
 if c[5]=="present" {println!("SUBMIT {:?}",t.submit_response_body(c[6].as_bytes()));}
 println!("P4 {:?}\nP5 {:?}",t.process_response_body(),t.process_logging());
 println!("STATUS {}",t.response_status().unwrap());
 assert_eq!(t.response_body().is_some(),c[5]=="present");
 println!("RUST_VIEW body={:?} retained={:?}",t.response_body(),t.retained_response_body());
 for m in t.messages(){println!("MSG {} {} DATA {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
}
```

### paired.cpp

```text
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <vector>
std::vector<std::string> split(const std::string&s){std::vector<std::string>v;size_t p=0,q;while((q=s.find('\t',p))!=std::string::npos){v.push_back(s.substr(p,q-p));p=q+1;}v.push_back(s.substr(p));return v;}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity e;std::cout<<"VERSION "<<e.whoAmI()<<"\n";modsecurity::RulesSet r;int n=r.loadFromUri(argv[1]);std::cout<<"LOAD "<<n<<" "<<r.getParserError()<<"\n";if(n<0)return 3;std::ifstream f(argv[2]);std::string l;while(std::getline(f,l)){auto c=split(l);if(c.size()!=7)return 4;std::cout<<"CASE "<<c[0]<<"\n";modsecurity::Transaction t(&e,&r,nullptr);
std::cout<<"CONNECTION "<<t.processConnection("127.0.0.1",32000,"127.0.0.1",80)<<"\nURI "<<t.processURI(c[1].c_str(),"GET","1.1")<<"\n";
t.addRequestHeader("Host","produce.invalid");
std::cout<<"P1 "<<t.processRequestHeaders()<<"\nP2 "<<t.processRequestBody()<<"\n";
if(c[2]!="-")t.addResponseHeader("Content-Type",c[2]);
if(c[3]!="-")t.addResponseHeader("Content-Length",c[3]);
std::cout<<"P3 "<<t.processResponseHeaders(std::stoi(c[4]),"HTTP/1.1")<<"\n";
if(c[5]=="present")std::cout<<"APPEND "<<t.appendResponseBody((const unsigned char*)c[6].data(),c[6].size())<<"\n";
std::cout<<"P4 "<<t.processResponseBody()<<"\nP5 "<<t.processLogging()<<"\nSTATUS "<<t.m_httpCodeReturned<<"\n";
for(const auto&m:t.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" DATA "<<m.m_data<<"\n";
}}
```

### selected.conf

```text
SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecRule REQUEST_METHOD "@streq GET" "id:987501,phase:1,pass,log,msg:'method',logdata:'%{REQUEST_METHOD}'"
SecRule REQUEST_URI "@streq /produce/apricot" "id:987502,phase:1,pass,log,msg:'route',logdata:'%{REQUEST_URI}'"
SecRule RESPONSE_BODY "@streq apricot" "id:987503,phase:4,pass,log,msg:'apricot',setvar:tx.label=apricot,logdata:'body=[%{RESPONSE_BODY}]'"
SecRule RESPONSE_BODY "@rx ^$" "id:987504,phase:4,pass,log,msg:'empty',setvar:tx.label=empty,logdata:'body=[%{RESPONSE_BODY}]'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 0" "id:987505,phase:4,pass,log,msg:'zero4',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 7" "id:987506,phase:4,pass,log,msg:'seven4',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 9" "id:987507,phase:4,pass,log,msg:'nine4',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecRule TX:label "@streq apricot" "id:987508,phase:5,pass,log,msg:'label-apricot',logdata:'%{TX.label}'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 0" "id:987509,phase:5,pass,log,msg:'zero5',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecAction "id:987510,phase:5,pass,log,msg:'finish len=[%{RESPONSE_CONTENT_LENGTH}]',logdata:'label=[%{TX.label}] body=[%{RESPONSE_BODY}] len=[%{RESPONSE_CONTENT_LENGTH}]'"
```

### disabled.conf

```text
SecRuleEngine On
SecResponseBodyAccess Off
SecResponseBodyMimeType text/plain
SecRule REQUEST_METHOD "@streq GET" "id:987501,phase:1,pass,log,msg:'method',logdata:'%{REQUEST_METHOD}'"
SecRule REQUEST_URI "@streq /produce/apricot" "id:987502,phase:1,pass,log,msg:'route',logdata:'%{REQUEST_URI}'"
SecRule RESPONSE_BODY "@streq apricot" "id:987503,phase:4,pass,log,msg:'apricot',setvar:tx.label=apricot,logdata:'body=[%{RESPONSE_BODY}]'"
SecRule RESPONSE_BODY "@rx ^$" "id:987504,phase:4,pass,log,msg:'empty',setvar:tx.label=empty,logdata:'body=[%{RESPONSE_BODY}]'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 0" "id:987505,phase:4,pass,log,msg:'zero4',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 7" "id:987506,phase:4,pass,log,msg:'seven4',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 9" "id:987507,phase:4,pass,log,msg:'nine4',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecRule TX:label "@streq apricot" "id:987508,phase:5,pass,log,msg:'label-apricot',logdata:'%{TX.label}'"
SecRule RESPONSE_CONTENT_LENGTH "@streq 0" "id:987509,phase:5,pass,log,msg:'zero5',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecAction "id:987510,phase:5,pass,log,msg:'finish len=[%{RESPONSE_CONTENT_LENGTH}]',logdata:'label=[%{TX.label}] body=[%{RESPONSE_BODY}] len=[%{RESPONSE_CONTENT_LENGTH}]'"
```

### minimal.conf

```text
SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecRule RESPONSE_CONTENT_LENGTH "@streq 0" "id:984321,phase:4,pass,log,msg:'direct zero',logdata:'%{RESPONSE_CONTENT_LENGTH}'"
SecAction "id:984322,phase:5,pass,log,msg:'macro',logdata:'len=[%{RESPONSE_CONTENT_LENGTH}]'"
```

### minimal-disabled.conf

```text
SecRuleEngine On
SecResponseBodyAccess Off
SecResponseBodyMimeType text/plain
SecAction "id:984322,phase:5,pass,log,msg:'macro',logdata:'len=[%{RESPONSE_CONTENT_LENGTH}]'"
```

### cases.tsv

```text
absent	/produce/apricot	text/plain	-	200	absent	
empty	/produce/apricot	text/plain	0	200	present	
positive	/produce/apricot	text/plain	99	200	present	apricot
negative	/produce/nectarine	text/plain	7	200	present	nectarine
fresh-absent	/produce/apricot	text/plain	7	204	absent	
unselected-absent	/produce/apricot	application/json	-	200	absent	
unselected-empty	/produce/apricot	application/json	0	200	present	
unselected-positive	/produce/apricot	application/json	7	200	present	apricot
missing-mime	/produce/apricot	-	-	200	absent	
fresh-empty	/produce/apricot	text/plain	-	204	present	
```

### minimal.tsv

```text
absent	/produce/apricot	text/plain	-	200	absent	
empty	/produce/apricot	text/plain	0	200	present	
unselected-absent	/produce/apricot	application/json	-	200	absent	
```

### isolated.tsv

```text
absent	/produce/apricot	text/plain	-	200	absent	
```

### selected-native.out

```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 10 
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987509 zero5 DATA 0
MSG 987510 finish len=[0] DATA label=[empty] body=[] len=[0]
CASE empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987509 zero5 DATA 0
MSG 987510 finish len=[0] DATA label=[empty] body=[] len=[0]
CASE positive
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987503 apricot DATA body=[apricot]
MSG 987506 seven4 DATA 7
MSG 987508 label-apricot DATA apricot
MSG 987510 finish len=[7] DATA label=[apricot] body=[apricot] len=[7]
CASE negative
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987507 nine4 DATA 9
MSG 987510 finish len=[9] DATA label=[] body=[nectarine] len=[9]
CASE fresh-absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 204
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987509 zero5 DATA 0
MSG 987510 finish len=[0] DATA label=[empty] body=[] len=[0]
CASE unselected-absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-positive
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE missing-mime
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE fresh-empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 204
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987509 zero5 DATA 0
MSG 987510 finish len=[0] DATA label=[empty] body=[] len=[0]
```

### selected-rust.out

```text
LOAD accepted
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987510 finish len=[] DATA label=[empty] body=[] len=[]
CASE empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987509 zero5 DATA 0
MSG 987510 finish len=[0] DATA label=[empty] body=[] len=[0]
CASE positive
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 7 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([97, 112, 114, 105, 99, 111, 116]) retained=Some([97, 112, 114, 105, 99, 111, 116])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987503 apricot DATA body=[apricot]
MSG 987506 seven4 DATA 7
MSG 987508 label-apricot DATA apricot
MSG 987510 finish len=[7] DATA label=[apricot] body=[apricot] len=[7]
CASE negative
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 9 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([110, 101, 99, 116, 97, 114, 105, 110, 101]) retained=Some([110, 101, 99, 116, 97, 114, 105, 110, 101])
MSG 987501 method DATA GET
MSG 987507 nine4 DATA 9
MSG 987510 finish len=[9] DATA label=[] body=[nectarine] len=[9]
CASE fresh-absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 204
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987510 finish len=[] DATA label=[empty] body=[] len=[]
CASE unselected-absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-positive
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([97, 112, 114, 105, 99, 111, 116]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE missing-mime
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE fresh-empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 204
RUST_VIEW body=Some([]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987504 empty DATA body=[]
MSG 987505 zero4 DATA 0
MSG 987509 zero5 DATA 0
MSG 987510 finish len=[0] DATA label=[empty] body=[] len=[0]
```

### disabled-native.out

```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 10 
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE positive
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE negative
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE fresh-absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 204
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-positive
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE missing-mime
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE fresh-empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 204
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
```

### disabled-rust.out

```text
LOAD accepted
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE positive
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([97, 112, 114, 105, 99, 111, 116]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE negative
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([110, 101, 99, 116, 97, 114, 105, 110, 101]) retained=Some([])
MSG 987501 method DATA GET
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE fresh-absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 204
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE unselected-positive
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([97, 112, 114, 105, 99, 111, 116]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE missing-mime
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
CASE fresh-empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 204
RUST_VIEW body=Some([]) retained=Some([])
MSG 987501 method DATA GET
MSG 987502 route DATA /produce/apricot
MSG 987510 finish len=[] DATA label=[] body=[] len=[]
```

### minimal-native.out

```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 2 
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[0]
CASE empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[0]
CASE unselected-absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 984322 macro DATA len=[]
```

### minimal-rust.out

```text
LOAD accepted
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[]
CASE empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([]) retained=Some([])
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[0]
CASE unselected-absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 984322 macro DATA len=[]
```

### minimal-disabled-native.out

```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 1 
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 984322 macro DATA len=[]
CASE empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND 1
P4 1
P5 1
STATUS 200
MSG 984322 macro DATA len=[]
CASE unselected-absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 984322 macro DATA len=[]
```

### minimal-disabled-rust.out

```text
LOAD accepted
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 984322 macro DATA len=[]
CASE empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=Some([]) retained=Some([])
MSG 984322 macro DATA len=[]
CASE unselected-absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 984322 macro DATA len=[]
```

### isolated-native.out

```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 2 
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
P4 1
P5 1
STATUS 200
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[0]
```

### isolated-rust.out

```text
LOAD accepted
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
P4 Ok(Continue)
P5 Ok(Continue)
STATUS 200
RUST_VIEW body=None retained=None
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[]
```


<!-- kon-swarm:f47db974cdb5029c45235b106a2d175d50a99e59c7a75055e097770a06c935d3 -->