## Independent integrated #1014 comparison: repaired originals, remaining framing gaps

Actual scratch product `git rev-parse HEAD`: **ea9fb6f581bc4ae31369dece9f8c677061d39642**. Prior execution checkout separately printed **918088f8155815271e8245f2bfa8baea46caadc1** (public #1002 comment 7790903618 baseline). PR head separately verified **6c00a61a0f1f0c80342366b57f950a6623b28b78**: this is integrated-main evidence, not execution of PR head. I located the new `rule_origin::terminal_tag_text_matrix` tests and checked-in native source, checked public #1002 comment 7790903618, then independently wrote and source-built the two clients below. No product edits, archived executables/scripts, instrumentation, external test traffic or intervention calls.

**22 configurations actually paired:** 10 agree (7 accepted, 3 declined), 12 native-accept/Rust-decline. Both programs, including prior Rust, read the **same physical files** under `/tmp/p2083/fixtures`; before/after SHA-256 verification succeeds. Native is installed unmodified v3.0.17. Each loaded ruleset is reused for fresh transactions OPTIONS, GET, OPTIONS, POST. Same URI `/pear`, HTTP/1.1, Host `pear.invalid`, 127.0.0.1:2083 -> 127.0.0.1:80, empty bodies, supplied response 200/HTTP/1.1 and Content-Type text/plain. Phases: connection, request headers, request body, response headers, response body, logging. Native URI call is URI, method, version `1.1`.

### Observed admission, messages and ordered bytes

| Cases | Integrated Rust | Native | Prior Rust |
|---|---|---|---|
| exact original-after, minimal-after | accept | accept | decline |
| new tabs, mixed, closed-next, single-lf, single-crlf | accept | accept | decline |
| new open-next, apostrophe, percent | decline | decline | decline |
| exact open-no-outer, bad-after-text | decline | accept | decline |
| new bare-cr, double-lf, crlf-blank, no-outer, text, space-text | decline | accept | decline |
| new min-cr, min-double-lf, min-crlf-blank, min-space-text | decline | accept | decline |

The exact reported original/minimal after-quote TAB gap **is repaired in this integrated revision**. Original retained IDs: 202001 then 202002; messages Index then Labels; tags linen then birch,birch,`hazel"\t` (terminal hex **68617a656c2209**). Minimal retains ID 204103 and that same tag. Counts from request headers through logging: [2,0,2,0] and [1,0,1,0].

New fruit cases retain ID **208301**, message **pear**, tag **kiwi**, then ID **208302**, message **plum**, tags **lime,lime,terminal**. Closed-next additionally retains ID **208303**, message **apple**, tag **peach**, in that order. Observed counts: [2,0,2,0] and [3,0,3,0]. One-rule minimal variants have ID **208304**, empty message/data, counts [1,0,1,0] on native. All accepted paired deterministic LOAD/TX/COUNT/MSG/TAG sequences match byte-for-byte. These are cumulative snapshots, not extra emitted events. Native phase returns were actually 1; Rust Ok(Continue); retained messages, not these integers, establish the outcome. Response 200 is input only.

New terminal hex observed on native (also Rust where accepted):
- tabs: `6d616e676f220909`; mixed: `6d616e676f220920200920`
- bare-cr / min-cr: **`6d616e676f22090d`**
- double-lf / min-double-lf: **`6d616e676f22090a0a`**
- crlf-blank / min-crlf-blank: **`6d616e676f2220090d0a0d0a`**
- space-text / min-space-text: **`6d616e676f22202070656172`**
- no-outer: `6d616e676f`; text: `6d616e676f220970656172`
- single-lf: `6d616e676f22090a`; single-crlf: `6d616e676f2220090d0a`.

**Two separate known residuals precisely rechecked:** exact open-no-outer native accepts tag `hazel` (`68617a656c`), ID 204103, counts [1,0,1,0]; exact bad-after-text native accepts `hazel"\tfruit` (`68617a656c22096672756974`), same ID/counts. Current and prior Rust reject both; neither is a native rejection control. Fruit-only equivalents reproduce each. New bare-CR, extra blank line (LF or CRLF), and space-plus-text minimal cases remain observable loading differences, not disconnected parser internals. All also reject on measured prior revision: **not demonstrated regressions introduced by #1014**. Root-cause equivalence among residuals is not established. Retain these cases under the existing terminal-tag scope; do not close the whole gap. No permanent repository edits in this read-only assignment.

### Checks, provenance and limitations

- Source-built native C++ client and both `RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example p2083` executions: exit 0.
- Initially empty target: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/p2083-clean-target cargo build --locked -p modsec --lib`: passed.
- `cargo test --locked -p modsec --test rule_origin`: **18 passed**, 0 filtered.
- `cargo test --locked -p modsec --test phase1 three_independent_transactions`: **1 passed**, 97 filtered.
- Independent projection/KAT assertions and before/after fixture hashes: passed.
- Workspace tests, Clippy, formatting, coverage and official/CRS suites: **not run** here. No dependency changes.

Rust/Cargo 1.100.1; Debian g++ 14.2.0; pkg-config 3.0.17, `-I/usr/local/include -lmodsecurity`; runtime `ModSecurity v3.0.17 (Linux)`. Official archive hash verified `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; installed configure `./configure --prefix=/usr/local --disable-static`. Supplied image, normal locked Cargo, no offline flag; clean target is not a separately provisioned image.

Normalization excludes only API-specific RETURN/URI_RETURN and exact diagnostic wording from equality; raw values/errors archived. Every deterministic transaction, phase, message/tag index and byte is retained. No timestamps/random IDs emitted. Silent native server callback; retained public messages compared, not callback/audit destination delivery. Other omissions: status/intervention APIs, captures, persistent collections, nonempty bodies, unrelated rule types, other metadata, Unicode, concurrency and complete grammar. **Finite benign local conformance, not final acceptance.**

### Complete direct reproduction inputs, clients and commands

Save JSON as `/tmp/p2083/inputs.json`, materializer as `materialize.py`, Rust as `probe.rs`, C++ as `probe.cpp`; commands below. JSON escapes denote actual ASCII bytes, no implicit final newline. Historical originals are verbatim; independently chosen labels/messages are fruit only.

<details><summary>Exact inputs</summary>

```json
{
  "original-after": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:202001,phase:1,pass,log,msg:'Index',tag:'linen'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:202002,phase:1,pass,log,msg:'Labels',tag:'birch',tag:'birch',tag:'hazel\"\t",
  "minimal-after": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:204103,phase:1,pass,log,tag:'hazel\"\t",
  "open-no-outer": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:204103,phase:1,pass,log,tag:'hazel",
  "bad-after-text": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:204103,phase:1,pass,log,tag:'hazel\"\tfruit",
  "tabs": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"\t\t",
  "mixed": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"\t  \t ",
  "bare-cr": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"\t\r",
  "double-lf": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"\t\n\n",
  "crlf-blank": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\" \t\r\n\r\n",
  "closed-next": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango'\"\t \r\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208303,phase:1,pass,log,msg:'apple',tag:'peach'\"\r\n",
  "open-next": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"\t \r\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208303,phase:1,pass,log,msg:'apple'\"\r\n",
  "apostrophe": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango'plum\"\t ",
  "percent": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango%plum\"\t ",
  "no-outer": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango",
  "text": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"\tpear",
  "space-text": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208301,phase:1,pass,log,msg:'pear',tag:'kiwi'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208302,phase:1,log,pass,msg:'plum',tag:'lime',tag:'lime',tag:'mango\"  pear",
  "min-cr": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208304,phase:1,pass,log,tag:'mango\"\t\r",
  "min-double-lf": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208304,phase:1,pass,log,tag:'mango\"\t\n\n",
  "min-crlf-blank": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208304,phase:1,pass,log,tag:'mango\" \t\r\n\r\n",
  "min-space-text": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208304,phase:1,pass,log,tag:'mango\"  pear",
  "single-lf": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208304,phase:1,pass,log,tag:'mango\"\t\n",
  "single-crlf": "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:208304,phase:1,pass,log,tag:'mango\" \t\r\n"
}

```
</details>

<details><summary>Materializer</summary>

```python
import json,pathlib
p=pathlib.Path('/tmp/p2083');(p/'fixtures').mkdir(parents=True,exist_ok=True)
cases=json.loads((p/'inputs.json').read_text())
for n,s in cases.items():(p/'fixtures'/f'{n}.conf').write_bytes(s.encode('ascii'))
(p/'manifest').write_text(''.join(f'{p}/fixtures/{n}.conf\n' for n in cases))

```
</details>

<details><summary>Rust client</summary>

```rust
use modsec::{Engine,Header,Request};
fn hx(s:&str)->String{s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main(){
 for path in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines(){
  println!("FILE\t{path}");
  let s=std::fs::read_to_string(path).unwrap();
  let r=match Engine.load(&s){Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR\nERROR\t{}",hx(&e.to_string()));continue;}};
  for (n,method) in ["OPTIONS","GET","OPTIONS","POST"].iter().enumerate(){
   println!("TX\t{n}\t{method}");
   let h=[Header{name:b"Host",value:b"pear.invalid"}];let rh=[Header{name:b"Content-Type",value:b"text/plain"}];
   let mut t=r.transaction(Request::with_uri(method.as_bytes(),b"/pear").with_protocol(b"HTTP/1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"2083").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&rh));
   for stage in 0..6{
    let v=match stage{0=>t.process_connection(),1=>t.process_request_headers(),2=>t.process_request_body(),3=>t.process_response_headers(),4=>t.process_response_body(),_=>t.process_logging()};
    println!("RETURN\t{stage}\t{v:?}");
    println!("COUNT\t{stage}\t{}",t.messages().len());
    for (j,m) in t.messages().iter().enumerate(){println!("MSG\t{stage}\t{j}\t{}\t{}\t{}",m.rule_id,hx(m.message.as_deref().unwrap_or("")),hx(m.logdata.as_deref().unwrap_or("")));for (k,tag) in m.tags.iter().enumerate(){println!("TAG\t{stage}\t{j}\t{k}\t{}",hx(tag));}}
   }
  }
 }
}

```
</details>

<details><summary>Native client</summary>

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <sstream>
#include <iomanip>
std::string hx(const std::string&s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(unsigned)c;return o.str();}
void quiet(void*,const void*){}
int main(int argc,char**argv){if(argc!=2)return 2;modsecurity::ModSecurity e;e.setServerLogCb(quiet);std::cerr<<e.whoAmI()<<"\n";std::ifstream f(argv[1]);std::string path;while(std::getline(f,path)){std::cout<<"FILE\t"<<path<<"\n";modsecurity::RulesSet r;int v=r.loadFromUri(path.c_str());std::cout<<"LOAD\t"<<(v<0?"ERR":"OK")<<"\n";if(v<0){std::cout<<"ERROR\t"<<hx(r.getParserError())<<"\n";continue;}int n=0;for(auto method:{"OPTIONS","GET","OPTIONS","POST"}){std::cout<<"TX\t"<<n++<<"\t"<<method<<"\n";modsecurity::Transaction t(&e,&r,nullptr);for(int stage=0;stage<6;stage++){int rc=0;switch(stage){case 0:rc=t.processConnection("127.0.0.1",2083,"127.0.0.1",80);break;case 1:std::cout<<"URI_RETURN\t"<<t.processURI("/pear",method,"1.1")<<"\n";t.addRequestHeader("Host","pear.invalid");rc=t.processRequestHeaders();break;case 2:rc=t.processRequestBody();break;case 3:t.addResponseHeader("Content-Type","text/plain");rc=t.processResponseHeaders(200,"HTTP/1.1");break;case 4:rc=t.processResponseBody();break;case 5:rc=t.processLogging();}
std::cout<<"RETURN\t"<<stage<<"\t"<<rc<<"\nCOUNT\t"<<stage<<"\t"<<t.m_rulesMessages.size()<<"\n";int j=0;for(const auto&m:t.m_rulesMessages){std::cout<<"MSG\t"<<stage<<"\t"<<j<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hx(m.m_message)<<"\t"<<hx(m.m_data)<<"\n";int k=0;for(const auto&tag:m.m_tags)std::cout<<"TAG\t"<<stage<<"\t"<<j<<"\t"<<k++<<"\t"<<hx(tag)<<"\n";j++;}}}}}

```
</details>

<details><summary>Commands</summary>

```bash
# Supplied kon-modsec:swarm-v2. Restore sources/fixtures under /tmp/p2083.
git worktree add --detach /tmp/p2083/product ea9fb6f581bc4ae31369dece9f8c677061d39642
git worktree add --detach /tmp/p2083/prior 918088f8155815271e8245f2bfa8baea46caadc1
python /tmp/p2083/materialize.py
sha256sum /tmp/p2083/fixtures/* > /tmp/p2083/fixtures-before.sha256
g++ -std=c++17 /tmp/p2083/probe.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/p2083/native > /tmp/p2083/native-build.log 2>&1
/tmp/p2083/native /tmp/p2083/manifest > /tmp/p2083/native.raw 2>/tmp/p2083/native.err
for version in product prior; do
 cp /tmp/p2083/probe.rs /tmp/p2083/$version/crates/modsec/examples/p2083.rs
 (cd /tmp/p2083/$version && git rev-parse HEAD > /tmp/p2083/$version-sha && RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example p2083 -- /tmp/p2083/manifest > /tmp/p2083/$version.raw 2>/tmp/p2083/$version-build-run.log)
done
# Executed product was /workspace in scratch; corresponding output named rust.raw.
cp /tmp/p2083/product.raw /tmp/p2083/rust.raw
sha256sum -c /tmp/p2083/fixtures-before.sha256
python /tmp/p2083/check.py
cd /tmp/p2083/product
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/p2083-clean-target cargo build --locked -p modsec --lib
cargo test --locked -p modsec --test rule_origin
cargo test --locked -p modsec --test phase1 three_independent_transactions

```
</details>


Complete durable source/fixture/raw-output/normalized/check/build-log/lockfile evidence: artifact `ec214a64-72d2-451f-92ec-16fd4bcc9df9`, SHA-256 `17818b8b83263664946d54ac964524dc53f43e21df49474044d690b3b0c6017d`. Initial executed evidence was also saved immediately as `639e354d-46c1-4f56-9695-82a7c5eb8560`. No binaries included. Source clients and all exact inputs are directly above, so public reproduction does not depend on private artifact access.

<!-- kon-swarm:9f8246243d4dc7b5dc4067ba5dcca290d4770684f6b92784a45c165eec389dad -->