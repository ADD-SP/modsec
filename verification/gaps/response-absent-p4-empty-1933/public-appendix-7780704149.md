## §5.5 public preservation appendix: RESPONSE-ABSENT-P4-EMPTY-1933

Supplement to my executed report #7780589711, supplied at explicit request so the original final evidence can be preserved in Git without private artifact access. This appendix republishes original final source, fixtures and observations only: **no new execution, tests, product edits, instrumentation, review vote or acceptance claim**. Receipts/discussion checked; no earlier appendix exists.

Executed product endpoint: `5e558a7d945d27c9f7a3fa7a9b7d6d648f826d18`; merged #954 head verified again: `e208951ab09a026004d39bb731f025ec764ab1c7`. Current mounted product `git rev-parse HEAD` also remains that executed endpoint. Native runtime: ModSecurity v3.0.17 (Linux), installed unmodified public API. Original final archive SHA-256: `529f34c10b4647884c053d155ee159339bcf7b9591d5cbfe1e8d58cd5f707b2b`.

**Open semantic difference, not attributed to #954:** without any response body append/submission, native emits phase-four empty-body rule 981206; Rust omits it. Both emit logging rule 981207. Explicit-empty control emits both on both clients. Host `None` versus empty getter alone is not the finding; actual rule messages differ. This is ordinary local pass/log conformance, not a security scenario. No regression origin was established by old-version execution.

### Literal shared fixtures
Save the following code blocks verbatim under `evidence/`. TSV uses literal tabs, with a final empty fifth field (a trailing tab on each line). Both clients read the **same physical files**, not separate generated configurations.

#### `absent-minimal.conf`
```apache
SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecRule RESPONSE_BODY "@rx ^$" "id:981206,phase:4,pass,log,msg:'empty4'"
SecAction "id:981207,phase:5,pass,log,msg:'b=%{RESPONSE_BODY}'"
```

#### `absent-minimal.tsv`
```tsv
absent	text/plain	204	absent	
empty	text/plain	204	multi	
```

For editors that strip trailing tabs, the exact TSV byte representation is `absent\ttext/plain\t204\tabsent\t\nempty\ttext/plain\t204\tmulti\t\n` (escapes here describe the literal block). Fixture SHA-256: conf `ed20ad8193979cbb54390a0b923a2a97cadd508c88f3f3c2b70cabfad3b5cf90`; TSV `0338b196069fec99ee747419ab20fcbccf43f844d40b6c951a79a4f8292a0eec`.

### Complete original reduced raw outcomes
No inferred native values. These are the complete original final minimal stdout files. Native stderr was empty. Rust compiler/build output was separate from stdout.

#### `native-absent-minimal.out`
```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 2 
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
VIEW submitted len=0 body= status=204
P4 1
VIEW after4 len=0 body= status=204
P5 1
VIEW after5 len=0 body= status=204
MSG 981206 empty4 DATA 
MSG 981207 b= DATA 
CASE empty
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
APPEND len=0 ret=1
VIEW submitted len=0 body= status=204
P4 1
VIEW after4 len=0 body= status=204
P5 1
VIEW after5 len=0 body= status=204
MSG 981206 empty4 DATA 
MSG 981207 b= DATA 
```

#### `rust-absent-minimal.out`
```text
LOAD accepted
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
VIEW submitted original=None retained=None status=Some(204)
P4 Ok(Continue)
VIEW after4 original=None retained=None status=Some(204)
P5 Ok(Continue)
VIEW after5 original=None retained=None status=Some(204)
MSG 981207 b= DATA 
OBS HOST 1 ResponseStatus { status: 204 }
OBS CALL ResponseHeaders 1 Continue
OBS CALL ResponseBody 1 Continue
OBS CALL Logging 1 Continue
CASE empty
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
SUBMIT Ok(ResponseBodySubmission { intervention_status: None, retained_len: 0 })
VIEW submitted original=Some((0, "")) retained=Some((0, "")) status=Some(204)
P4 Ok(Continue)
VIEW after4 original=Some((0, "")) retained=Some((0, "")) status=Some(204)
P5 Ok(Continue)
VIEW after5 original=Some((0, "")) retained=Some((0, "")) status=Some(204)
MSG 981206 empty4 DATA 
MSG 981207 b= DATA 
OBS HOST 1 ResponseStatus { status: 204 }
OBS CALL ResponseHeaders 1 Continue
OBS HOST 2 ResponseBodySubmitted { present: true, byte_len: 0 }
OBS CALL ResponseBody 1 Continue
OBS CALL Logging 1 Continue
```

### Original broader-matrix differing transaction rows
The original TSV row is `absent\ttext/plain\t204\tabsent\t`. Below are the complete transaction blocks from `native-shared.out` and `rust-shared.out`; the respective `native-partial.out` and `rust-partial.out` absent blocks are byte-identical to these (limits 32 and 6/ProcessPartial). Native's extra actual message is 981106. Correlated logging messages remain visible on both.

#### `native-shared.out`: complete absent transaction
```text
CASE absent
CONNECTION 1
URI 1
P1 1
P2 1
P3 1
VIEW submitted len=0 body= status=204
P4 1
VIEW after4 len=0 body= status=204
P5 1
VIEW after5 len=0 body= status=204
MSG 981101 method-ok DATA 
MSG 981102 uri-ok DATA 
MSG 981103 s3=204 DATA 
MSG 981104 s4=204;b= DATA 
MSG 981106 empty4 DATA 
MSG 981107 s5=204;b= DATA body=
MSG 981109 empty5 DATA 
```

#### `rust-shared.out`: complete absent transaction
```text
CASE absent
P1 Ok(Continue)
P2 Ok(Continue)
P3 Ok(Continue)
VIEW submitted original=None retained=None status=Some(204)
P4 Ok(Continue)
VIEW after4 original=None retained=None status=Some(204)
P5 Ok(Continue)
VIEW after5 original=None retained=None status=Some(204)
MSG 981101 method-ok DATA 
MSG 981102 uri-ok DATA 
MSG 981103 s3=204 DATA 
MSG 981104 s4=204;b= DATA 
MSG 981107 s5=204;b= DATA body=
MSG 981109 empty5 DATA 
OBS HOST 1 ResponseStatus { status: 204 }
OBS CALL ResponseHeaders 1 Continue
OBS CALL ResponseBody 1 Continue
OBS CALL Logging 1 Continue
```

### Final original public client sources
These are the final clients used for the original full matrix and the reduced two-row fixture, not newly simplified substitutes. Only the two reduced rows are needed below; other mode branches are retained unchanged. The Rust assertions concern public host state/borrowing and observers; no native counterpart is invented for pointer identity or observer events. No binary or draft source is included.

#### `native.cpp`
```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(const std::string &s,char c) {std::vector<std::string> v;size_t p=0,q;while((q=s.find(c,p))!=std::string::npos){v.push_back(s.substr(p,q-p));p=q+1;}v.push_back(s.substr(p));return v;}
void view(modsecurity::Transaction &t,const char *at) {size_t n=t.getResponseBodyLength();const char *p=t.getResponseBody();std::cout<<"VIEW "<<at<<" len="<<n<<" body="<<std::string(p?p:"",n)<<" status="<<t.m_httpCodeReturned<<"\n";}
void append(modsecurity::Transaction &t,const std::string &s) {int r=t.appendResponseBody((const unsigned char*)s.data(),s.size());std::cout<<"APPEND len="<<s.size()<<" ret="<<r<<"\n";}
int main(int argc,char **argv){if(argc!=3)return 2;modsecurity::ModSecurity e;std::cout<<"VERSION "<<e.whoAmI()<<"\n";modsecurity::RulesSet r;int loaded=r.loadFromUri(argv[1]);std::cout<<"LOAD "<<loaded<<" "<<r.getParserError()<<"\n";if(loaded<0)return 3;std::ifstream f(argv[2]);std::string l;while(std::getline(f,l)){auto c=split(l,'\t');if(c.size()!=5)return 4;std::cout<<"CASE "<<c[0]<<"\n";modsecurity::Transaction t(&e,&r,nullptr);std::cout<<"CONNECTION "<<t.processConnection("127.0.0.1",32000,"127.0.0.1",80)<<"\n";std::cout<<"URI "<<t.processURI("/orchard","GET","1.1")<<"\n";t.addRequestHeader("Host","orchard.invalid");std::cout<<"P1 "<<t.processRequestHeaders()<<"\nP2 "<<t.processRequestBody()<<"\n";t.addResponseHeader("Content-Type",c[1]);if(c[3]=="early")append(t,c[4]);std::cout<<"P3 "<<t.processResponseHeaders(std::stoi(c[2]),"HTTP/1.1")<<"\n";if(c[3]=="update"){t.updateStatusCode(202);std::cout<<"UPDATE status="<<t.m_httpCodeReturned<<"\n";}if(c[3]!="absent"&&c[3]!="zero"&&c[3]!="early"){for(auto &s:split(c[4],'|'))append(t,s);}if(c[3]=="duplicate")append(t,"kiwi");view(t,"submitted");std::cout<<"P4 "<<t.processResponseBody()<<"\n";if(c[3]=="late")append(t,"kiwi");view(t,"after4");std::cout<<"P5 "<<t.processLogging()<<"\n";view(t,"after5");for(const auto &m:t.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" DATA "<<m.m_data<<"\n";}}
```

#### `rust.rs`
```rust
use modsec::{
    Engine, Header, HostStateObservation, Observer, PhaseCallObservation, PhaseEvent, Request,
    RequestBodyBuffer, RequestBodySegments,
};
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug, Default)]
struct Seen(Arc<Mutex<Vec<String>>>);
impl Observer for Seen {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_host_state(&self, e: HostStateObservation) {
        self.0
            .lock()
            .unwrap()
            .push(format!("HOST {} {:?}", e.ordinal, e.state));
    }
    fn on_phase_call(&self, e: PhaseCallObservation) {
        self.0.lock().unwrap().push(format!(
            "CALL {:?} {} {:?}",
            e.phase, e.invocation, e.result
        ));
    }
}
fn view(t: &modsec::Transaction<'_, '_>, at: &str) {
    let b = t.response_body();
    let r = t.retained_response_body();
    println!(
        "VIEW {at} original={:?} retained={:?} status={:?}",
        b.map(|x| (x.len(), String::from_utf8_lossy(x))),
        r.map(|x| (x.len(), String::from_utf8_lossy(x))),
        t.response_status()
    );
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&a[1]).unwrap();
    let cases = std::fs::read_to_string(&a[2]).unwrap();
    let observe = a.get(3).is_some_and(|x| x == "observe");
    let seen = Seen::default();
    let mut rules = Engine.load(&source).unwrap();
    println!("LOAD accepted");
    if observe {
        rules = rules.with_phase_observer(seen.clone());
    }
    for line in cases.lines() {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 5);
        println!("CASE {}", c[0]);
        seen.0.lock().unwrap().clear();
        let chunks: Vec<_> = c[4].split('|').map(str::as_bytes).collect();
        let mut seg = RequestBodySegments::new();
        if c[3] != "zero" {
            for p in &chunks {
                seg.append(p).unwrap();
            }
        }
        let mut duplicate = RequestBodySegments::new();
        duplicate.append(b"kiwi").unwrap();
        let mut early_storage = RequestBodyBuffer::new();
        early_storage.append(b"fig").unwrap();
        let mut late_storage = RequestBodyBuffer::new();
        late_storage.append(b"fig").unwrap();
        let mut storage = RequestBodyBuffer::new();
        let mut retry = RequestBodyBuffer::new();
        retry.append(b"fig").unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: c[1].as_bytes(),
        }];
        let reqheaders = [Header {
            name: b"Host",
            value: b"orchard.invalid",
        }];
        let mut t = rules.transaction(
            Request::with_uri(b"GET", b"/orchard")
                .with_headers(&reqheaders)
                .with_protocol(b"HTTP/1.1")
                .with_remote_addr(b"127.0.0.1")
                .with_remote_port(b"32000")
                .with_server_addr(b"127.0.0.1")
                .with_server_port(b"80"),
        );
        println!(
            "P1 {:?}\nP2 {:?}",
            t.process_request_headers(),
            t.process_request_body()
        );
        t.attach_response_headers(&headers).unwrap();
        if c[3] == "early" {
            let n = seen.0.lock().unwrap().len();
            let e = t.submit_response_body_segments(&seg, &mut early_storage);
            println!("EARLY {e:?}");
            assert!(e.is_err());
            assert_eq!(seen.0.lock().unwrap().len(), n);
        }
        t.attach_response_status(c[2].parse().unwrap()).unwrap();
        t.attach_response_protocol(b"HTTP/1.1").unwrap();
        println!("P3 {:?}", t.process_response_headers());
        if c[3] == "update" {
            println!("UPDATE {:?}", t.update_response_status(202));
            assert_eq!(t.response_status(), Some(202));
        }
        if c[3] != "absent" && c[3] != "early" {
            let r = if c[3] == "whole" {
                t.submit_response_body(c[4].as_bytes())
                    .map_err(|e| format!("{e:?}"))
            } else {
                t.submit_response_body_segments(&seg, &mut storage)
                    .map_err(|e| format!("{e:?}"))
            };
            println!("SUBMIT {r:?}");
            assert!(r.is_ok());
            let b = t.response_body().unwrap();
            assert_eq!(b, chunks.concat());
            if c[3] == "single" || c[3] == "whole" {
                assert_eq!(b.as_ptr(), c[4].as_ptr());
                println!("POINTER direct-borrow=true");
            } else if chunks.len() > 1 {
                assert_ne!(b.as_ptr(), chunks[0].as_ptr());
                println!("POINTER coalesced=true");
            }
        }
        if c[3] == "duplicate" {
            let n = seen.0.lock().unwrap().len();
            let e = t.submit_response_body_segments(&duplicate, &mut retry);
            println!("DUPLICATE {e:?}");
            assert!(e.is_err());
            assert_eq!(seen.0.lock().unwrap().len(), n);
        }
        view(&t, "submitted");
        println!("P4 {:?}", t.process_response_body());
        if c[3] == "late" {
            let n = seen.0.lock().unwrap().len();
            let e = t.submit_response_body_segments(&duplicate, &mut late_storage);
            println!("LATE {e:?}");
            assert!(e.is_err());
            assert_eq!(seen.0.lock().unwrap().len(), n);
        }
        view(&t, "after4");
        println!("P5 {:?}", t.process_logging());
        view(&t, "after5");
        for m in t.messages() {
            println!(
                "MSG {} {} DATA {}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        if observe {
            let events = seen.0.lock().unwrap();
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e.contains("ResponseBodySubmitted"))
                    .count(),
                usize::from(c[3] != "absent" && c[3] != "early")
            );
            assert_eq!(events.iter().filter(|e| e.starts_with("CALL")).count(), 3);
            for e in events.iter() {
                println!("OBS {e}");
            }
        }
        drop(t);
        if c[3] == "early" {
            assert_eq!(early_storage.as_slice(), b"fig");
        }
        if c[3] == "duplicate" {
            assert_eq!(retry.as_slice(), b"fig");
        }
        if c[3] == "late" {
            assert_eq!(late_storage.as_slice(), b"fig");
        }
    }
}
```

### Isolated clean reproduction commands and initial state
From a clean checkout of the **executed product endpoint**, with the four literal source/fixture files above saved under `evidence/`:
```sh
test "$(git rev-parse HEAD)" = 5e558a7d945d27c9f7a3fa7a9b7d6d648f826d18
pkg-config --modversion modsecurity  # original: 3.0.17
cp evidence/rust.rs crates/modsec/examples/probe954.rs
g++ -std=c++17 -Wall -Wextra evidence/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe954-native
/tmp/probe954-native "$PWD/evidence/absent-minimal.conf" "$PWD/evidence/absent-minimal.tsv" > /tmp/native-absent-minimal.out 2> /tmp/native-absent-minimal.err
cargo run --locked -p modsec --example probe954 -- "$PWD/evidence/absent-minimal.conf" "$PWD/evidence/absent-minimal.tsv" observe > /tmp/rust-absent-minimal.out 2> /tmp/rust-absent-minimal-build.log
# Optional original observer-disabled invocation (original non-observer output agreed):
cargo run --locked -p modsec --example probe954 -- "$PWD/evidence/absent-minimal.conf" "$PWD/evidence/absent-minimal.tsv" > /tmp/rust-absent-minimal-noobserver.out 2> /tmp/rust-absent-minimal-noobserver-build.log
```
Compile from source only; no archived executable is needed. Normal locked Cargo, not offline dependency resolution. Use the pinned checkout's Cargo.lock (original SHA-256 `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`). Original tools: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05), g++ Debian 14.2.0-19. `RUSTFLAGS` and `CARGO_BUILD_TARGET` unset; native flags `-I/usr/local/include -lmodsecurity`; dev-profile Rust execution. Official archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Native optional components from original build: MaxMind 1.12.2, GeoIP 1.6.12, curl 8.14.1, YAJL 2.1.0, libxml2 2.9.14, Lua 5.4.7, PCRE2 10.46, SSDEEP found/version unknown; LMDB disabled.

Both reuse one loaded ruleset, fresh transactions in TSV order, no request body. GET `/orchard`, HTTP/1.1; Host `orchard.invalid`; connection 127.0.0.1:32000 → 127.0.0.1:80. P1 then P2; response Content-Type text/plain; status 204/protocol HTTP/1.1; P3. Absent row makes no append/submission; empty row makes one zero-length native append or one Rust completed submission containing an empty slice. Then readback, P4, readback, P5, readback, ordered public rule messages. Native `processURI` order is URI, method, version. This adapter intentionally compares append versus completed submission, not ABI identity. Rust observers are optional host-only observations.

No normalization is needed for the reduced rule-ID/message contrast. Raw results above retain separate host readbacks, phase results, statuses and observer facts; native phase integer 1 alone is not treated as matching. Opaque Rust observer transaction tokens are not printed, while per-transaction event ordinals and ordering are retained.

Scope remains the original ordinary synthetic offline fixture study. No live traffic, policy changes, disruptive rules, intervention queries, instrumentation, binaries, secrets or private scenarios. No audit-sink, persistence, allocation-failure, invalid/binary-body, native-pointer, repeated-phase, performance, random or unsafe conclusion. This appendix does not execute a fix or close the gap and does not establish full compatibility. Prior build/test results remain as reported in #7780589711; no additional build, test, Clippy or formatting result is asserted here.


<!-- kon-swarm:c1f52001cdfd21ff4f8ac003cba08e57403144de4c35d4549f1b45d01c344208 -->