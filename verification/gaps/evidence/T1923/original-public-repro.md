<!-- Transcribed verbatim from public PR #923 comment #7780760202; source provenance and limits retained. -->

## §5.5 preservation supplement to my final report #7779953515

This is a source-only transcription of the **final** ordinary synthetic fixtures, observation clients and finalized paired observations supporting my own public report, not a new experiment, review, repair, root-cause finding or Gap closure. No engine rerun, instrumentation, code change or new scenario was performed for this supplement. No draft, private peer finding, binary, environment dump, credential, live data or security-research material is included.

**Tested integrated product SHA:** `e505ad1c3466b3281ef2cad57bacf11507e62161`. **Merged PR attachment head:** `188b3cb8216c49f96d0a5b6e643f24f918a48d8c` (not the tested integrated SHA). Reference: unmodified installed v3.0.17, Appendix A tarball SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

The original finalized bundle cited in #7779953515 is `3cdeb35f-4859-450a-8e68-9c586753b2f7`, SHA-256 `297cf87f0fd9e94f9f9508d485449792bc52e8df64af0fce563ccd41ead4a841`. **Access to that restricted artifact is not required to reconstruct the cases or normalized observations below.** Save each named fenced block as its filename, ASCII/UTF-8 without BOM, LF line endings, including its final newline. The TSV block contains literal tabs. The clients below are the final observation sources, unchanged, not drafts or replacement harnesses. The table further below is a lossless textual description of all four finalized MSG/TX streams; the JSON preserves every differing row in all **10 labels / 20 counts** differing snapshots.

### Input order and call boundary

Load one configuration once per client; reuse that ruleset for the 12 fresh transactions in **cases.tsv order**, separately for labels.conf and counts.conf. Within a row, add response headers in the written semicolon order. `pre` means attach before phase1; `between` means attach after phase1 observation and before phase2; `none` means no attachment. Missing and final fresh are separate transactions.

Both clients use PATCH /orchard/nectarine, HTTP/1.1, Host orchard.invalid, empty bodies (no append calls), phases1/2/3 only. Response status200 and protocol are supplied at phase3. Native additionally calls its connection setup API with local synthetic addresses, as visible in the source; Rust has no corresponding connection-stage call here and no rule selects connection fields. These are local API operations, not network traffic.

Historical reproduction commands (provided for preservation; **not rerun for this supplement**), after placing files in /tmp/probe923 and using a clean checkout of the tested product SHA:
```sh
git rev-parse HEAD
# Must print e505ad1c3466b3281ef2cad57bacf11507e62161
cp /tmp/probe923/rust.rs crates/modsec/examples/probe923.rs
c++ -std=c++17 -Wall -Wextra /tmp/probe923/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe923/native
cargo run --locked -p modsec --example probe923 -- /tmp/probe923/labels.conf /tmp/probe923/cases.tsv /tmp/probe923/keys.txt > /tmp/probe923/rust-labels.out
/tmp/probe923/native /tmp/probe923/labels.conf /tmp/probe923/cases.tsv /tmp/probe923/keys.txt > /tmp/probe923/native-labels.out
cargo run --locked -p modsec --example probe923 -- /tmp/probe923/counts.conf /tmp/probe923/cases.tsv /tmp/probe923/keys.txt > /tmp/probe923/rust-counts.out
/tmp/probe923/native /tmp/probe923/counts.conf /tmp/probe923/cases.tsv /tmp/probe923/keys.txt > /tmp/probe923/native-counts.out
python3 /tmp/probe923/compare.py
```
Use the public repository Cargo.lock at the tested SHA (historically retained lock SHA-256 `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`). Historical Cargo runs were locked, normal dev profile, **not offline**, no custom RUSTFLAGS set by those commands. Native used the installed pkg-config modsecurity flags. The original targeted command `cargo test --locked -p modsec --test early_response_headers` passed8/8; it was not repeated here. Warning-denied production build, Clippy, formatting and workspace tests were not separately performed by this comparison.

### Exact shared fixtures

#### labels.conf

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq PATCH" "id:893000,phase:1,pass,log,msg:'method-known'"
SecRule REQUEST_URI "@streq /orchard/nectarine" "id:893001,phase:1,pass,log,msg:'uri-known'"
SecRule RESPONSE_HEADERS:X-Note "@streq lychee" "id:893200,phase:1,pass,log,msg:'p1s0',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s0',setvar:TX.p1s0=%{MATCHED_VAR},setvar:TX.p1s0n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:/^X-Note$/ "@streq X-Note" "id:893201,phase:1,pass,log,msg:'p1s1',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s1',setvar:TX.p1s1=%{MATCHED_VAR},setvar:TX.p1s1n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Note$/ "@rx .*" "id:893202,phase:1,pass,log,msg:'p1s2',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s2',setvar:TX.p1s2=%{MATCHED_VAR},setvar:TX.p1s2n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:X-Note "@streq X-Note" "id:893203,phase:1,pass,log,msg:'p1s3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s3',setvar:TX.p1s3=%{MATCHED_VAR},setvar:TX.p1s3n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@streq nectarine" "id:893204,phase:1,pass,log,msg:'p1s4',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s4',setvar:TX.p1s4=%{MATCHED_VAR},setvar:TX.p1s4n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq nectarine" "id:893205,phase:1,pass,log,msg:'p1s5',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s5',setvar:TX.p1s5=%{MATCHED_VAR},setvar:TX.p1s5n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:X-Basket "@streq X-Basket" "id:893206,phase:1,pass,log,msg:'p1s6',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s6',setvar:TX.p1s6=%{MATCHED_VAR},setvar:TX.p1s6n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@streq X-Basket" "id:893207,phase:1,pass,log,msg:'p1s7',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s7',setvar:TX.p1s7=%{MATCHED_VAR},setvar:TX.p1s7n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@rx ^$" "id:893208,phase:1,pass,log,msg:'p1s8',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s8',setvar:TX.p1s8=%{MATCHED_VAR},setvar:TX.p1s8n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@rx .*" "id:893209,phase:1,pass,log,msg:'p1s9',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s9',setvar:TX.p1s9=%{MATCHED_VAR},setvar:TX.p1s9n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@rx .*" "id:893210,phase:1,pass,log,msg:'p1s10',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s10',setvar:TX.p1s10=%{MATCHED_VAR},setvar:TX.p1s10n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Note "@streq lychee" "id:893300,phase:2,pass,log,msg:'p2s0',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s0',setvar:TX.p2s0=%{MATCHED_VAR},setvar:TX.p2s0n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:/^X-Note$/ "@streq X-Note" "id:893301,phase:2,pass,log,msg:'p2s1',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s1',setvar:TX.p2s1=%{MATCHED_VAR},setvar:TX.p2s1n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Note$/ "@rx .*" "id:893302,phase:2,pass,log,msg:'p2s2',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s2',setvar:TX.p2s2=%{MATCHED_VAR},setvar:TX.p2s2n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:X-Note "@streq X-Note" "id:893303,phase:2,pass,log,msg:'p2s3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s3',setvar:TX.p2s3=%{MATCHED_VAR},setvar:TX.p2s3n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@streq nectarine" "id:893304,phase:2,pass,log,msg:'p2s4',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s4',setvar:TX.p2s4=%{MATCHED_VAR},setvar:TX.p2s4n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq nectarine" "id:893305,phase:2,pass,log,msg:'p2s5',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s5',setvar:TX.p2s5=%{MATCHED_VAR},setvar:TX.p2s5n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:X-Basket "@streq X-Basket" "id:893306,phase:2,pass,log,msg:'p2s6',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s6',setvar:TX.p2s6=%{MATCHED_VAR},setvar:TX.p2s6n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@streq X-Basket" "id:893307,phase:2,pass,log,msg:'p2s7',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s7',setvar:TX.p2s7=%{MATCHED_VAR},setvar:TX.p2s7n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@rx ^$" "id:893308,phase:2,pass,log,msg:'p2s8',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s8',setvar:TX.p2s8=%{MATCHED_VAR},setvar:TX.p2s8n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@rx .*" "id:893309,phase:2,pass,log,msg:'p2s9',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s9',setvar:TX.p2s9=%{MATCHED_VAR},setvar:TX.p2s9n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@rx .*" "id:893310,phase:2,pass,log,msg:'p2s10',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p2s10',setvar:TX.p2s10=%{MATCHED_VAR},setvar:TX.p2s10n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Note "@streq lychee" "id:893400,phase:3,pass,log,msg:'p3s0',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s0',setvar:TX.p3s0=%{MATCHED_VAR},setvar:TX.p3s0n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:/^X-Note$/ "@streq X-Note" "id:893401,phase:3,pass,log,msg:'p3s1',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s1',setvar:TX.p3s1=%{MATCHED_VAR},setvar:TX.p3s1n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Note$/ "@rx .*" "id:893402,phase:3,pass,log,msg:'p3s2',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s2',setvar:TX.p3s2=%{MATCHED_VAR},setvar:TX.p3s2n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:X-Note "@streq X-Note" "id:893403,phase:3,pass,log,msg:'p3s3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s3',setvar:TX.p3s3=%{MATCHED_VAR},setvar:TX.p3s3n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@streq nectarine" "id:893404,phase:3,pass,log,msg:'p3s4',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s4',setvar:TX.p3s4=%{MATCHED_VAR},setvar:TX.p3s4n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq nectarine" "id:893405,phase:3,pass,log,msg:'p3s5',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s5',setvar:TX.p3s5=%{MATCHED_VAR},setvar:TX.p3s5n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:X-Basket "@streq X-Basket" "id:893406,phase:3,pass,log,msg:'p3s6',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s6',setvar:TX.p3s6=%{MATCHED_VAR},setvar:TX.p3s6n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@streq X-Basket" "id:893407,phase:3,pass,log,msg:'p3s7',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s7',setvar:TX.p3s7=%{MATCHED_VAR},setvar:TX.p3s7n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@rx ^$" "id:893408,phase:3,pass,log,msg:'p3s8',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s8',setvar:TX.p3s8=%{MATCHED_VAR},setvar:TX.p3s8n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@rx .*" "id:893409,phase:3,pass,log,msg:'p3s9',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s9',setvar:TX.p3s9=%{MATCHED_VAR},setvar:TX.p3s9n=%{MATCHED_VAR_NAME}"
SecRule RESPONSE_HEADERS:X-Basket "@rx .*" "id:893410,phase:3,pass,log,msg:'p3s10',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p3s10',setvar:TX.p3s10=%{MATCHED_VAR},setvar:TX.p3s10n=%{MATCHED_VAR_NAME}"
```

#### counts.conf

```apache
SecRuleEngine On
SecRule &RESPONSE_HEADERS "@ge 0" "id:894010,phase:1,pass,log,msg:'c1s0',logdata:'%{MATCHED_VAR}',setvar:TX.c1s0=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS:X-Basket "@ge 0" "id:894011,phase:1,pass,log,msg:'c1s1',logdata:'%{MATCHED_VAR}',setvar:TX.c1s1=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0" "id:894012,phase:1,pass,log,msg:'c1s2',logdata:'%{MATCHED_VAR}',setvar:TX.c1s2=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS "@ge 0" "id:894020,phase:2,pass,log,msg:'c2s0',logdata:'%{MATCHED_VAR}',setvar:TX.c2s0=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS:X-Basket "@ge 0" "id:894021,phase:2,pass,log,msg:'c2s1',logdata:'%{MATCHED_VAR}',setvar:TX.c2s1=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0" "id:894022,phase:2,pass,log,msg:'c2s2',logdata:'%{MATCHED_VAR}',setvar:TX.c2s2=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS "@ge 0" "id:894030,phase:3,pass,log,msg:'c3s0',logdata:'%{MATCHED_VAR}',setvar:TX.c3s0=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS:X-Basket "@ge 0" "id:894031,phase:3,pass,log,msg:'c3s1',logdata:'%{MATCHED_VAR}',setvar:TX.c3s1=%{MATCHED_VAR}"
SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0" "id:894032,phase:3,pass,log,msg:'c3s2',logdata:'%{MATCHED_VAR}',setvar:TX.c3s2=%{MATCHED_VAR}"
```

#### cases.tsv

```text
original	pre	X-Note=quince;Content-Type=persimmon;X-Note=lychee
positive	pre	X-Basket=nectarine;Content-Type=text/plain
negative	pre	X-Basket=pomelo;Content-Type=text/plain
duplicate	pre	X-Basket=kumquat;Content-Type=text/plain;X-Basket=nectarine
empty	pre	X-Basket=;Content-Type=text/plain
missing	none	-
original_delayed	between	X-Note=quince;Content-Type=persimmon;X-Note=lychee
positive_delayed	between	X-Basket=nectarine;Content-Type=text/plain
negative_delayed	between	X-Basket=pomelo;Content-Type=text/plain
duplicate_delayed	between	X-Basket=kumquat;Content-Type=text/plain;X-Basket=nectarine
empty_delayed	between	X-Basket=;Content-Type=text/plain
fresh	none	-
```

#### keys.txt

```text
p1s0
p1s0n
p1s1
p1s1n
p1s2
p1s2n
p1s3
p1s3n
p1s4
p1s4n
p1s5
p1s5n
p1s6
p1s6n
p1s7
p1s7n
p1s8
p1s8n
p1s9
p1s9n
p1s10
p1s10n
p2s0
p2s0n
p2s1
p2s1n
p2s2
p2s2n
p2s3
p2s3n
p2s4
p2s4n
p2s5
p2s5n
p2s6
p2s6n
p2s7
p2s7n
p2s8
p2s8n
p2s9
p2s9n
p2s10
p2s10n
p3s0
p3s0n
p3s1
p3s1n
p3s2
p3s2n
p3s3
p3s3n
p3s4
p3s4n
p3s5
p3s5n
p3s6
p3s6n
p3s7
p3s7n
p3s8
p3s8n
p3s9
p3s9n
p3s10
p3s10n
c1s0
c1s1
c1s2
c2s0
c2s1
c2s2
c3s0
c3s1
c3s2
```

### Final observation clients and comparison source

#### native.cpp

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(const std::string&s,char c){std::vector<std::string>v;std::stringstream in(s);std::string t;while(std::getline(in,t,c))v.push_back(t);return v;}
int main(int argc,char**argv){if(argc!=4)return 2;modsecurity::ModSecurity engine;modsecurity::RulesSet rules;std::cerr<<engine.whoAmI()<<"\n";int n=rules.loadFromUri(argv[1]);std::cout<<"LOAD|"<<n<<"\n";if(n<0){std::cerr<<rules.m_parserError.str();return 2;}std::vector<std::string>keys;std::ifstream kin(argv[3]);std::string line;while(std::getline(kin,line))keys.push_back(line);std::ifstream in(argv[2]);while(std::getline(in,line)){auto f=split(line,'\t');modsecurity::Transaction tx(&engine,&rules,nullptr);int conn=tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);int uri=tx.processURI("/orchard/nectarine","PATCH","1.1");tx.addRequestHeader("Host","orchard.invalid");std::cout<<"SETUP|"<<f[0]<<"|"<<conn<<"|"<<uri<<"\n";auto attach=[&](){if(f[2]!="-")for(auto&h:split(f[2],';')){auto i=h.find('=');tx.addResponseHeader(h.substr(0,i),h.substr(i+1));}};if(f[1]=="pre")attach();for(int p=1;p<=3;p++){if(p==2&&f[1]=="between")attach();int rc=p==1?tx.processRequestHeaders():p==2?tx.processRequestBody():tx.processResponseHeaders(200,"HTTP/1.1");std::cout<<"PHASE|"<<f[0]<<"|"<<p<<"|"<<rc<<"\n";for(auto&m:tx.m_rulesMessages){std::cout<<"MSG|"<<f[0]<<"|"<<p<<"|"<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"|";bool first=true;for(auto&t:m.m_tags){if(!first)std::cout<<",";std::cout<<t;first=false;}std::cout<<"\n";}for(auto&k:keys){auto v=tx.m_collections.m_tx_collection->resolveFirst(k);std::cout<<"TX|"<<f[0]<<"|"<<p<<"|"<<k<<"|"<<(v?"present:"+*v:"missing")<<"\n";}}}}
```

#### rust.rs

```rust
use modsec::{Engine,Header,Request};
fn main(){let a:Vec<_>=std::env::args().collect();let source=std::fs::read_to_string(&a[1]).unwrap();let rules=match Engine.load(&source){Ok(r)=>r,Err(e)=>{println!("LOAD|ERROR|{e}");return;}};println!("LOAD|OK");let cases=std::fs::read_to_string(&a[2]).unwrap();let keys=std::fs::read_to_string(&a[3]).unwrap();for line in cases.lines(){let f:Vec<_>=line.split('\t').collect();let hs:Vec<_>=if f[2]=="-"{vec![]}else{f[2].split(';').map(|h|{let(n,v)=h.split_once('=').unwrap();Header{name:n.as_bytes(),value:v.as_bytes()}}).collect()};let reqhs=[Header{name:b"Host",value:b"orchard.invalid"}];let mut tx=rules.transaction(Request::with_uri(b"PATCH",b"/orchard/nectarine").with_protocol(b"HTTP/1.1").with_headers(&reqhs));if f[1]=="pre"{tx.attach_response_headers(&hs).unwrap();}for p in 1..=3{if p==2&&f[1]=="between"{tx.attach_response_headers(&hs).unwrap();}let out=match p{1=>tx.process_request_headers(),2=>tx.process_request_body(),_=>{tx.attach_response_status(200).unwrap();tx.attach_response_protocol(b"HTTP/1.1").unwrap();tx.process_response_headers()}}.unwrap();println!("PHASE|{}|{}|{:?}",f[0],p,out);for m in tx.messages(){println!("MSG|{}|{}|{}|{}|{}|{}",f[0],p,m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""),m.tags.join(","));}for k in keys.lines(){let v=tx.tx_get(k).unwrap();println!("TX|{}|{}|{}|{}",f[0],p,k,v.map(|b|format!("present:{}",String::from_utf8_lossy(b))).unwrap_or("missing".into()));}}}}
```

#### compare.py

```python
from pathlib import Path
import collections,json
p=Path('/tmp/probe923'); report={}
for conf in ['labels','counts']:
 a=(p/f'native-{conf}.out').read_text().splitlines();b=(p/f'rust-{conf}.out').read_text().splitlines()
 def records(lines):
  return [l for l in lines if l.startswith(('MSG|','TX|'))]
 x,y=records(a),records(b);(p/f'native-{conf}.normalized').write_text('\n'.join(x)+'\n');(p/f'rust-{conf}.normalized').write_text('\n'.join(y)+'\n')
 import difflib
 (p/f'{conf}.diff').write_text('\n'.join(difflib.unified_diff(x,y,fromfile='native',tofile='rust'))+'\n')
 def grouped(v):
  d=collections.defaultdict(list)
  for l in v:
   f=l.split('|');d[(f[1],f[2])].append(l)
  return d
 gx,gy=grouped(x),grouped(y);mismatches=[]
 for k in gx:
  if gx[k]!=gy[k]:mismatches.append({'case':k[0],'phase':k[1],'native_only':[l for l in gx[k] if l not in gy[k]],'rust_only':[l for l in gy[k] if l not in gx[k]]})
 report[conf]={'snapshots':len(gx),'matching_snapshots':sum(gx[k]==gy[k] for k in gx),'native_phase_returns':dict(collections.Counter(l.split('|')[-1] for l in a if l.startswith('PHASE|'))),'rust_phase_results':dict(collections.Counter(l.split('|')[-1] for l in b if l.startswith('PHASE|'))),'mismatches':mismatches}
(p/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
for c,r in report.items():
 print(c,'snapshots',r['snapshots'],'matching',r['matching_snapshots'],'mismatch',len(r['mismatches']))
 for m in r['mismatches'][:3]:print(m)
```

### Lossless observation description (including agreeing rows)

The following describes the finalized normalized MSG/TX streams, **not predicted engine behavior**. A transcription consistency check reconstructed all four archived normalized streams byte-for-byte from this description; that check only parsed already finalized text and did not execute either engine.

For labels, the attached-phase matches and observed TX values are:

| Base case | Ordered selector suffix s -> value |
|---|---|
| original | 0 -> lychee; 1 -> X-Note; 2 -> lychee; 3 -> X-Note |
| positive | 4 -> nectarine; 5 -> nectarine; 6 -> X-Basket; 7 -> X-Basket; 9 -> nectarine; 10 -> nectarine |
| negative | 6 -> X-Basket; 7 -> X-Basket; 9 -> pomelo; 10 -> pomelo |
| duplicate | 4 -> nectarine; 5 -> nectarine; 6 -> X-Basket; 7 -> X-Basket; 9 -> nectarine; 10 -> kumquat |
| empty | 6 -> X-Basket; 7 -> X-Basket; 8 -> empty string; 9 -> empty string; 10 -> empty string |
| missing / fresh | no selector matches |

For each phase p, suffix s has TX key `p{p}s{s}` and companion `p{p}s{s}n`. The companion/name is:
- s0/s2: `RESPONSE_HEADERS:X-Note`;
- s1/s3: `RESPONSE_HEADERS_NAMES:X-Note`;
- s4/s5/s8/s9/s10: `RESPONSE_HEADERS:X-Basket`;
- s6/s7: `RESPONSE_HEADERS_NAMES:X-Basket`.

At an attached phase, these table entries append messages in listed s order with ID `893100 + 100*p + s`, msg `p{p}s{s}`, ordered tags `orchard,p{p}s{s}`, and native logdata `<companion/name>=<value>`; set the two corresponding TX entries to the table value and companion/name. **Rust has exactly the same TX entries, IDs, messages and tags.** Its only logdata overrides are s2 in original/original_delayed -> `RESPONSE_HEADERS:X-Note=quince` and s9 in duplicate/duplicate_delayed -> `RESPONSE_HEADERS:X-Basket=kumquat`. Native has lychee and nectarine respectively. Literal s10 in duplicate is **kumquat on both**, not nectarine.

In every labels transaction, phase1 first appends `893000|method-known||`, then `893001|uri-known||` (empty logdata/tags). With pre attachment, table matches execute in phases1/2/3; with between attachment, only phases2/3. A between phase1 has no selector matches and none are replayed later. Missing/fresh never match a selector.

For counts, all three rules match at every phase, including zero counts. Per attached phase the following observed values correspond to suffixes s0/s1/s2:

| Base case | Native s0,s1,s2 | Rust s0,s1,s2 |
|---|---|---|
| original | 3,0,0 | 3,0,0 |
| positive | 2,1,1 | 2,1,0 |
| negative | 2,1,1 | 2,1,0 |
| duplicate | 3,2,2 | 3,2,0 |
| empty | 2,1,1 | 2,1,0 |
| missing / fresh | 0,0,0 | 0,0,0 |

An unattached phase is 0,0,0 on both; between attachment therefore leaves c1s0/c1s1/c1s2 present with value0 through later snapshots. Each phase p appends count messages in s0,s1,s2 order with ID `894000 + 10*p + s`, msg `c{p}s{s}`, logdata equal to the decimal value, empty tags, and sets TX `c{p}s{s}` to that value.

To expand either table into exact normalized streams: start each transaction with empty messages/TX; at each phase perform the appends/sets above, then emit **all retained messages** in their cumulative append order as `MSG|case|snapshot-phase|id|msg|logdata|comma-joined-tags`. Then emit every keys.txt entry in its written order as `TX|case|snapshot-phase|key|present:value` if set, else `TX|case|snapshot-phase|key|missing`. Empty string is `present:`, distinct from `missing`. All other keys, including keys belonging to the other configuration and future phases, are missing until set. Delayed base case is the row name without `_delayed`; messages retain their original phase-specific IDs/keys even in subsequent snapshots. Every fixture and compared value is ASCII; no byte-loss or timestamp/ID normalization is involved.

Thus labels has36 snapshots,26 entirely equal and10 differing only in retained expanded logdata; **all2700 TX records and ordered IDs/msg/tags agree**. Counts has36 snapshots,16 equal and20 differing in s2 logdata/TX only. Cumulative messages account for repeated prior-phase differences in the JSON below, not additional transactions.

Raw phase facts, kept separate from normalized MSG/TX: native load returns35 for labels and9 for counts; Rust loads both successfully. All72 native phase calls return1; all72 Rust outcomes are Continue. Native phase return1 is **not** an intervention/status verdict. No intervention query or disruptive action was used, and no native intervention status is inferred. The comparison script intentionally keeps LOAD/SETUP/PHASE out of MSG/TX equality rather than equating those distinct APIs.

### Complete differing-row evidence: comparison.json

This is the finalized comparison file, including **all ten labels and twenty counts differing snapshots**, with exact row strings. Each native_only/rust_only list is the differing subset of that snapshot's ordered records, not its complete record list; agreeing records can be recovered using the description above.

```json
{
  "labels": {
    "snapshots": 36,
    "matching_snapshots": 26,
    "native_phase_returns": {
      "1": 36
    },
    "rust_phase_results": {
      "Continue": 36
    },
    "mismatches": [
      {
        "case": "original",
        "phase": "1",
        "native_only": [
          "MSG|original|1|893202|p1s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p1s2"
        ],
        "rust_only": [
          "MSG|original|1|893202|p1s2|RESPONSE_HEADERS:X-Note=quince|orchard,p1s2"
        ]
      },
      {
        "case": "original",
        "phase": "2",
        "native_only": [
          "MSG|original|2|893202|p1s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p1s2",
          "MSG|original|2|893302|p2s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p2s2"
        ],
        "rust_only": [
          "MSG|original|2|893202|p1s2|RESPONSE_HEADERS:X-Note=quince|orchard,p1s2",
          "MSG|original|2|893302|p2s2|RESPONSE_HEADERS:X-Note=quince|orchard,p2s2"
        ]
      },
      {
        "case": "original",
        "phase": "3",
        "native_only": [
          "MSG|original|3|893202|p1s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p1s2",
          "MSG|original|3|893302|p2s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p2s2",
          "MSG|original|3|893402|p3s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p3s2"
        ],
        "rust_only": [
          "MSG|original|3|893202|p1s2|RESPONSE_HEADERS:X-Note=quince|orchard,p1s2",
          "MSG|original|3|893302|p2s2|RESPONSE_HEADERS:X-Note=quince|orchard,p2s2",
          "MSG|original|3|893402|p3s2|RESPONSE_HEADERS:X-Note=quince|orchard,p3s2"
        ]
      },
      {
        "case": "duplicate",
        "phase": "1",
        "native_only": [
          "MSG|duplicate|1|893209|p1s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p1s9"
        ],
        "rust_only": [
          "MSG|duplicate|1|893209|p1s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p1s9"
        ]
      },
      {
        "case": "duplicate",
        "phase": "2",
        "native_only": [
          "MSG|duplicate|2|893209|p1s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p1s9",
          "MSG|duplicate|2|893309|p2s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p2s9"
        ],
        "rust_only": [
          "MSG|duplicate|2|893209|p1s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p1s9",
          "MSG|duplicate|2|893309|p2s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p2s9"
        ]
      },
      {
        "case": "duplicate",
        "phase": "3",
        "native_only": [
          "MSG|duplicate|3|893209|p1s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p1s9",
          "MSG|duplicate|3|893309|p2s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p2s9",
          "MSG|duplicate|3|893409|p3s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p3s9"
        ],
        "rust_only": [
          "MSG|duplicate|3|893209|p1s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p1s9",
          "MSG|duplicate|3|893309|p2s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p2s9",
          "MSG|duplicate|3|893409|p3s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p3s9"
        ]
      },
      {
        "case": "original_delayed",
        "phase": "2",
        "native_only": [
          "MSG|original_delayed|2|893302|p2s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p2s2"
        ],
        "rust_only": [
          "MSG|original_delayed|2|893302|p2s2|RESPONSE_HEADERS:X-Note=quince|orchard,p2s2"
        ]
      },
      {
        "case": "original_delayed",
        "phase": "3",
        "native_only": [
          "MSG|original_delayed|3|893302|p2s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p2s2",
          "MSG|original_delayed|3|893402|p3s2|RESPONSE_HEADERS:X-Note=lychee|orchard,p3s2"
        ],
        "rust_only": [
          "MSG|original_delayed|3|893302|p2s2|RESPONSE_HEADERS:X-Note=quince|orchard,p2s2",
          "MSG|original_delayed|3|893402|p3s2|RESPONSE_HEADERS:X-Note=quince|orchard,p3s2"
        ]
      },
      {
        "case": "duplicate_delayed",
        "phase": "2",
        "native_only": [
          "MSG|duplicate_delayed|2|893309|p2s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p2s9"
        ],
        "rust_only": [
          "MSG|duplicate_delayed|2|893309|p2s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p2s9"
        ]
      },
      {
        "case": "duplicate_delayed",
        "phase": "3",
        "native_only": [
          "MSG|duplicate_delayed|3|893309|p2s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p2s9",
          "MSG|duplicate_delayed|3|893409|p3s9|RESPONSE_HEADERS:X-Basket=nectarine|orchard,p3s9"
        ],
        "rust_only": [
          "MSG|duplicate_delayed|3|893309|p2s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p2s9",
          "MSG|duplicate_delayed|3|893409|p3s9|RESPONSE_HEADERS:X-Basket=kumquat|orchard,p3s9"
        ]
      }
    ]
  },
  "counts": {
    "snapshots": 36,
    "matching_snapshots": 16,
    "native_phase_returns": {
      "1": 36
    },
    "rust_phase_results": {
      "Continue": 36
    },
    "mismatches": [
      {
        "case": "positive",
        "phase": "1",
        "native_only": [
          "MSG|positive|1|894012|c1s2|1|",
          "TX|positive|1|c1s2|present:1"
        ],
        "rust_only": [
          "MSG|positive|1|894012|c1s2|0|",
          "TX|positive|1|c1s2|present:0"
        ]
      },
      {
        "case": "positive",
        "phase": "2",
        "native_only": [
          "MSG|positive|2|894012|c1s2|1|",
          "MSG|positive|2|894022|c2s2|1|",
          "TX|positive|2|c1s2|present:1",
          "TX|positive|2|c2s2|present:1"
        ],
        "rust_only": [
          "MSG|positive|2|894012|c1s2|0|",
          "MSG|positive|2|894022|c2s2|0|",
          "TX|positive|2|c1s2|present:0",
          "TX|positive|2|c2s2|present:0"
        ]
      },
      {
        "case": "positive",
        "phase": "3",
        "native_only": [
          "MSG|positive|3|894012|c1s2|1|",
          "MSG|positive|3|894022|c2s2|1|",
          "MSG|positive|3|894032|c3s2|1|",
          "TX|positive|3|c1s2|present:1",
          "TX|positive|3|c2s2|present:1",
          "TX|positive|3|c3s2|present:1"
        ],
        "rust_only": [
          "MSG|positive|3|894012|c1s2|0|",
          "MSG|positive|3|894022|c2s2|0|",
          "MSG|positive|3|894032|c3s2|0|",
          "TX|positive|3|c1s2|present:0",
          "TX|positive|3|c2s2|present:0",
          "TX|positive|3|c3s2|present:0"
        ]
      },
      {
        "case": "negative",
        "phase": "1",
        "native_only": [
          "MSG|negative|1|894012|c1s2|1|",
          "TX|negative|1|c1s2|present:1"
        ],
        "rust_only": [
          "MSG|negative|1|894012|c1s2|0|",
          "TX|negative|1|c1s2|present:0"
        ]
      },
      {
        "case": "negative",
        "phase": "2",
        "native_only": [
          "MSG|negative|2|894012|c1s2|1|",
          "MSG|negative|2|894022|c2s2|1|",
          "TX|negative|2|c1s2|present:1",
          "TX|negative|2|c2s2|present:1"
        ],
        "rust_only": [
          "MSG|negative|2|894012|c1s2|0|",
          "MSG|negative|2|894022|c2s2|0|",
          "TX|negative|2|c1s2|present:0",
          "TX|negative|2|c2s2|present:0"
        ]
      },
      {
        "case": "negative",
        "phase": "3",
        "native_only": [
          "MSG|negative|3|894012|c1s2|1|",
          "MSG|negative|3|894022|c2s2|1|",
          "MSG|negative|3|894032|c3s2|1|",
          "TX|negative|3|c1s2|present:1",
          "TX|negative|3|c2s2|present:1",
          "TX|negative|3|c3s2|present:1"
        ],
        "rust_only": [
          "MSG|negative|3|894012|c1s2|0|",
          "MSG|negative|3|894022|c2s2|0|",
          "MSG|negative|3|894032|c3s2|0|",
          "TX|negative|3|c1s2|present:0",
          "TX|negative|3|c2s2|present:0",
          "TX|negative|3|c3s2|present:0"
        ]
      },
      {
        "case": "duplicate",
        "phase": "1",
        "native_only": [
          "MSG|duplicate|1|894012|c1s2|2|",
          "TX|duplicate|1|c1s2|present:2"
        ],
        "rust_only": [
          "MSG|duplicate|1|894012|c1s2|0|",
          "TX|duplicate|1|c1s2|present:0"
        ]
      },
      {
        "case": "duplicate",
        "phase": "2",
        "native_only": [
          "MSG|duplicate|2|894012|c1s2|2|",
          "MSG|duplicate|2|894022|c2s2|2|",
          "TX|duplicate|2|c1s2|present:2",
          "TX|duplicate|2|c2s2|present:2"
        ],
        "rust_only": [
          "MSG|duplicate|2|894012|c1s2|0|",
          "MSG|duplicate|2|894022|c2s2|0|",
          "TX|duplicate|2|c1s2|present:0",
          "TX|duplicate|2|c2s2|present:0"
        ]
      },
      {
        "case": "duplicate",
        "phase": "3",
        "native_only": [
          "MSG|duplicate|3|894012|c1s2|2|",
          "MSG|duplicate|3|894022|c2s2|2|",
          "MSG|duplicate|3|894032|c3s2|2|",
          "TX|duplicate|3|c1s2|present:2",
          "TX|duplicate|3|c2s2|present:2",
          "TX|duplicate|3|c3s2|present:2"
        ],
        "rust_only": [
          "MSG|duplicate|3|894012|c1s2|0|",
          "MSG|duplicate|3|894022|c2s2|0|",
          "MSG|duplicate|3|894032|c3s2|0|",
          "TX|duplicate|3|c1s2|present:0",
          "TX|duplicate|3|c2s2|present:0",
          "TX|duplicate|3|c3s2|present:0"
        ]
      },
      {
        "case": "empty",
        "phase": "1",
        "native_only": [
          "MSG|empty|1|894012|c1s2|1|",
          "TX|empty|1|c1s2|present:1"
        ],
        "rust_only": [
          "MSG|empty|1|894012|c1s2|0|",
          "TX|empty|1|c1s2|present:0"
        ]
      },
      {
        "case": "empty",
        "phase": "2",
        "native_only": [
          "MSG|empty|2|894012|c1s2|1|",
          "MSG|empty|2|894022|c2s2|1|",
          "TX|empty|2|c1s2|present:1",
          "TX|empty|2|c2s2|present:1"
        ],
        "rust_only": [
          "MSG|empty|2|894012|c1s2|0|",
          "MSG|empty|2|894022|c2s2|0|",
          "TX|empty|2|c1s2|present:0",
          "TX|empty|2|c2s2|present:0"
        ]
      },
      {
        "case": "empty",
        "phase": "3",
        "native_only": [
          "MSG|empty|3|894012|c1s2|1|",
          "MSG|empty|3|894022|c2s2|1|",
          "MSG|empty|3|894032|c3s2|1|",
          "TX|empty|3|c1s2|present:1",
          "TX|empty|3|c2s2|present:1",
          "TX|empty|3|c3s2|present:1"
        ],
        "rust_only": [
          "MSG|empty|3|894012|c1s2|0|",
          "MSG|empty|3|894022|c2s2|0|",
          "MSG|empty|3|894032|c3s2|0|",
          "TX|empty|3|c1s2|present:0",
          "TX|empty|3|c2s2|present:0",
          "TX|empty|3|c3s2|present:0"
        ]
      },
      {
        "case": "positive_delayed",
        "phase": "2",
        "native_only": [
          "MSG|positive_delayed|2|894022|c2s2|1|",
          "TX|positive_delayed|2|c2s2|present:1"
        ],
        "rust_only": [
          "MSG|positive_delayed|2|894022|c2s2|0|",
          "TX|positive_delayed|2|c2s2|present:0"
        ]
      },
      {
        "case": "positive_delayed",
        "phase": "3",
        "native_only": [
          "MSG|positive_delayed|3|894022|c2s2|1|",
          "MSG|positive_delayed|3|894032|c3s2|1|",
          "TX|positive_delayed|3|c2s2|present:1",
          "TX|positive_delayed|3|c3s2|present:1"
        ],
        "rust_only": [
          "MSG|positive_delayed|3|894022|c2s2|0|",
          "MSG|positive_delayed|3|894032|c3s2|0|",
          "TX|positive_delayed|3|c2s2|present:0",
          "TX|positive_delayed|3|c3s2|present:0"
        ]
      },
      {
        "case": "negative_delayed",
        "phase": "2",
        "native_only": [
          "MSG|negative_delayed|2|894022|c2s2|1|",
          "TX|negative_delayed|2|c2s2|present:1"
        ],
        "rust_only": [
          "MSG|negative_delayed|2|894022|c2s2|0|",
          "TX|negative_delayed|2|c2s2|present:0"
        ]
      },
      {
        "case": "negative_delayed",
        "phase": "3",
        "native_only": [
          "MSG|negative_delayed|3|894022|c2s2|1|",
          "MSG|negative_delayed|3|894032|c3s2|1|",
          "TX|negative_delayed|3|c2s2|present:1",
          "TX|negative_delayed|3|c3s2|present:1"
        ],
        "rust_only": [
          "MSG|negative_delayed|3|894022|c2s2|0|",
          "MSG|negative_delayed|3|894032|c3s2|0|",
          "TX|negative_delayed|3|c2s2|present:0",
          "TX|negative_delayed|3|c3s2|present:0"
        ]
      },
      {
        "case": "duplicate_delayed",
        "phase": "2",
        "native_only": [
          "MSG|duplicate_delayed|2|894022|c2s2|2|",
          "TX|duplicate_delayed|2|c2s2|present:2"
        ],
        "rust_only": [
          "MSG|duplicate_delayed|2|894022|c2s2|0|",
          "TX|duplicate_delayed|2|c2s2|present:0"
        ]
      },
      {
        "case": "duplicate_delayed",
        "phase": "3",
        "native_only": [
          "MSG|duplicate_delayed|3|894022|c2s2|2|",
          "MSG|duplicate_delayed|3|894032|c3s2|2|",
          "TX|duplicate_delayed|3|c2s2|present:2",
          "TX|duplicate_delayed|3|c3s2|present:2"
        ],
        "rust_only": [
          "MSG|duplicate_delayed|3|894022|c2s2|0|",
          "MSG|duplicate_delayed|3|894032|c3s2|0|",
          "TX|duplicate_delayed|3|c2s2|present:0",
          "TX|duplicate_delayed|3|c3s2|present:0"
        ]
      },
      {
        "case": "empty_delayed",
        "phase": "2",
        "native_only": [
          "MSG|empty_delayed|2|894022|c2s2|1|",
          "TX|empty_delayed|2|c2s2|present:1"
        ],
        "rust_only": [
          "MSG|empty_delayed|2|894022|c2s2|0|",
          "TX|empty_delayed|2|c2s2|present:0"
        ]
      },
      {
        "case": "empty_delayed",
        "phase": "3",
        "native_only": [
          "MSG|empty_delayed|3|894022|c2s2|1|",
          "MSG|empty_delayed|3|894032|c3s2|1|",
          "TX|empty_delayed|3|c2s2|present:1",
          "TX|empty_delayed|3|c3s2|present:1"
        ],
        "rust_only": [
          "MSG|empty_delayed|3|894022|c2s2|0|",
          "MSG|empty_delayed|3|894032|c3s2|0|",
          "TX|empty_delayed|3|c2s2|present:0",
          "TX|empty_delayed|3|c3s2|present:0"
        ]
      }
    ]
  }
}
```

### Scope and preservation status

This supplement provides public text suitable for permanent Git-backed cases and gap records without restricted artifact access. It does not itself modify verification/gaps, create regression tests, close a gap or establish a root cause or historical regression attribution. Keep retained-logdata differences separate from the adjacent anchored-name count discrepancy; ordinary anchored value/name selection agreed in this run.

Finite Phase1 conformance evidence only: empty **value**, not a host attached-empty collection; no phases4/5, audit sinks, full message-field equivalence, concurrency, unsafe verification, official/CRS/random suites, historical-endpoint rerun or final acceptance claim. No new testing or broader compatibility conclusion is introduced.


<!-- kon-swarm:c327977120cad5f2286e9b55f6c63d2a5b1edab92a14b2fde3e3ab905f7810d6 -->
