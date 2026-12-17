## Independent integrated #1048 comparison: target boundary agrees; known open-suffix limitation remains

This is a new executed Phase 1 §5.1/§5.3/§5.5 observation, **not acceptance or a general CR compatibility claim**. Actual source product checkout `/tmp/t2155/product` (fresh local clone) printed and asserted `d0e1cfae0696ec72e3d2fa467a9e14558c858eac`. Primary checkout and assigned task fork were independently the same SHA. The merged PR head is separately verified as `a32df06130f84abd3cf29c74ed1daa3c6e2ac259`; I executed integrated main, not the PR branch. Previous independent comparison #1036/#7793846158 executed `a2f7404bb182bae016c634fa378ad8840548dada`; that old product was **not rerun**.

I first located `crates/modsec/tests/rule_origin/closed_tag_cr.rs` and inspected its two integration tests and checked-in paired native/Rust consumer sources, plus the installed official reading-logs example. I then wrote and source-compiled the attached working consumers and a new finite matrix, not archived executables/scripts. No product edits, interventions, instrumentation, network transactions, external/untrusted input files, policy corpus or security tests.

### Observed results (one physical file per configuration)

28 configurations = the exact original public **fresh-closed-cr-next** fixture from #7793846158 + **27 newly designed configurations**. New cases use HEAD and independent REQUEST_URI /quince matching, IDs 315501 onward, distinct numbered fruit labels; they differ from author OPTIONS-only tests. 16 next-declaration variants combine no/space/tab/space-tab padding with CR, five CRs, CRCRLF and mixed CRLF/LF/CR neighbors. Four EOF controls, LF and CRLF next-declaration controls, two significant open-suffix limitations, open-following-rule and malformed-following-declaration rejection controls, and one open-EOF run control complete the matrix.

| Observation | Actual result |
|---|---|
| Native accepts | 26/28 |
| Rust accepts, both file/text APIs | 24/28 |
| Load + ordered messages, tags, msg/logdata, physical file origin agreement | 26/28 |
| Text projection agreement (source origins excluded because Rust text API has none) | 26/28 |
| Native file/text consistency; Rust file/text semantic consistency | 28/28 each |
| Exact original fresh-closed-cr-next | Both accept; OPTIONS logs 213001,213002,213003; GET miss logs none; repeated OPTIONS restores same IDs |
| New closed CR next witness | Both accept; see below |
| Open following rule / malformed following declaration | Both reject with syntax/action/variable parsing errors; no execution counted |

Actual original labels: messages citrus/date/melon, tags fig; grape,grape,nectarine; currant, middle logdata raisin, in order. These were observed from native public `m_rulesMessages` and Rust `messages()`, not inferred from a phase integer.

Concrete NEW `new-none-cr-next` paired witness, same ruleset reused in each client:
- HEAD /quince: **315501,315502,315503**; messages kumquat0,pomelo0,mulberry0; tags persimmon0; lychee0,lychee0,rambutan0; gooseberry0; middle logdata tamarind0.
- GET /quince: **315502 only** (method miss, URI hit).
- HEAD /plum: **315501,315503** (URI miss; following declaration demonstrably remains live).
- Repeated HEAD /quince: **315501,315502,315503**.
- OPTIONS /pear and POST /pear: **no messages** in this new fixture.

The source checker verifies declaration-derived ordered IDs separately against BOTH actual clients on every accepted configuration and every phase; it verifies repeated transactions, misses, the exact two-difference set, and retained open-tag suffix bytes. Rust additionally asserts public rule-label metadata equals the actual message's phase/message/logdata/ordered duplicate tags. Native has no equivalent Rust metadata API; its emitted public rule-message metadata is the behavioral comparison, not an assumed internal parser representation. File origins match exactly in the paired file run, including CR-only same-physical-line accounting. No AST/token/internal parser equality is claimed.

### Retained actionable limitations (same known open-significant-suffix family)

These are NOT closed-tag regressions or newly claimed roots; preserve under terminal-tag-literal-001 rather than closing that broader gap:
1. `new-open-significant-text`: native accepts and HEAD /quince logs **315721,315722**; final tag is literal `rambutan22" \tguava` (tab byte retained). Rust file/text reject syntax.
2. `new-open-significant-comment`: native accepts and HEAD /quince logs **315731,315732**; final tag is literal `rambutan23"\n# mango\r\n`. Rust file/text reject action syntax.

Both native observations retain the suffix as tag bytes; the text/comment is not reported as an independently parsed declaration. The open-EOF CR/LF-only run control agrees and retains the run. The remaining 24 configurations accept on both sides and have identical observable projections; two further configurations reject on both sides. No new mismatch was found within the ordinary closed-tag boundary family tested here.

### Matched invocations and normalization

Each program reads exactly the paths in the same manifest, and both text modes read those same files' bytes. SHA-256 verified unchanged before/after. Fresh ruleset per file; eight distinct transactions, ordered OPTIONS /pear, GET /pear, OPTIONS /pear, POST /pear, HEAD /quince, GET /quince, HEAD /plum, HEAD /quince. Connection 127.0.0.1:2083 -> 127.0.0.1:80; protocol HTTP/1.1; Host quince.invalid; empty request and response bodies (no append calls); response Content-Type text/plain and supplied status 200. Calls: connection, URI setup (native URI FIRST, method SECOND, version THIRD), request headers, request body, response headers, response body, logging. Native URI argument order has independent method/URI positive and miss witnesses above.

All native phase returns actually observed **1**, URI setup **1** (208 successful transactions per mode); Rust phase results actually observed **Ok(Continue)** (192 transactions per mode). These are reported separately, not equated as raw integers or used alone to infer a match. **No intervention/status query was made and no native intervention status is inferred.** Supplied response status 200 is an input, not a measured intervention outcome. Both rule sets contain only pass/log actions.

Normalization keeps LOAD, TX, COUNT, MSG, TAG, and (file comparison only) ORIGIN records in order. Values are hex byte projections; duplicate tags remain duplicated. Errors' wording and native load count are retained raw but not required equal. No time/random ID normalization was needed; transactions retain their distinct ordered indices. Reject/reject agreement is load behavior, never a successful transaction count.

### Commands, build provenance and limits

- New scratch source build: `g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native`: passed.
- Normal locked Cargo (not offline): `cargo run --locked -p modsec --example t2155_pair -- /tmp/t2155/manifest {file,text}`: both passed after fixing a consumer-only LoadError/SourceError branch type mismatch. Initial failed build log retained; final client compiles warning-free.
- Separate product build: `RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib`: passed.
- Targeted regressions: `cargo test --locked -p modsec --test rule_origin`: **22 passed**; `cargo test --locked -p modsec --test phase1 three_independent_transactions`: **1 passed, 97 filtered**.
- Clippy, formatting and workspace-wide suite: **not run in this comparison**, not silently treated as passing. No source/dependency change was proposed.
- rustc 1.100.1 (20ddd0171), Cargo 1.100.1, GNU C++ 14.2.0; installed pkg-config 3.0.17 and runtime `ModSecurity v3.0.17 (Linux)`; library /usr/local/lib/libmodsecurity.so.3.0.17. Official source archive SHA-256 **f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50**, matching Appendix A. No native source modifications; installed optional-component build is used as supplied, no cross-build portability claim. Lockfile, exact versions, build logs and source-only repro commands retained.

Omissions: no general CR framing, chain semantics, arbitrary variables/actions, persistent storage, CRS/official corpora, audit sink, intervention behavior, FFI/unsafe safety audit, fuzz/random quota, performance, or full acceptance. Distinct finite configurations count once, not multiplied by modes or repeated transactions. Publicly reproducible sources and all fixtures accompany the evidence; no private conclusions are relayed. The original comparison's historical result is context only; all results above are newly executed on the asserted main.

<details><summary>native.cpp</summary>

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
#include <iterator>
std::string hex(const std::string &s) { std::ostringstream o; for(unsigned char c:s) o<<std::hex<<std::setfill('0')<<std::setw(2)<<unsigned(c); return o.str(); }
void quiet(void*, const void*) {}
int main(int argc,char**argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity engine; engine.setServerLogCb(quiet);
 std::cerr<<engine.whoAmI()<<"\n";
 std::ifstream manifest(argv[1]); std::string path;
 while(std::getline(manifest,path)) {
  std::cout<<"FILE\t"<<path<<"\n"; modsecurity::RulesSet rules;
  std::ifstream f(path,std::ios::binary); std::string bytes((std::istreambuf_iterator<char>(f)),{});
  int loaded=std::string(argv[2])=="file"?rules.loadFromUri(path.c_str()):rules.load(bytes.c_str(),path);
  std::cout<<"LOAD\t"<<(loaded<0?"ERR":"OK")<<"\nNATIVE_LOAD_COUNT\t"<<loaded<<"\n";
  if(loaded<0){std::cout<<"ERROR\t"<<hex(rules.getParserError())<<"\n";continue;}
  const char* methods[]={"OPTIONS","GET","OPTIONS","POST","HEAD","GET","HEAD","HEAD"};
  const char* uris[]={"/pear","/pear","/pear","/pear","/quince","/quince","/plum","/quince"};
  for(int i=0;i<8;i++) {
   std::cout<<"TX\t"<<i<<"\t"<<methods[i]<<"\t"<<uris[i]<<"\n";
   modsecurity::Transaction tx(&engine,&rules,nullptr);
   for(int phase=0;phase<6;phase++) {
    int result=0;
    switch(phase) {
     case 0: result=tx.processConnection("127.0.0.1",2083,"127.0.0.1",80);break;
     case 1:
      std::cout<<"URI_RETURN\t"<<tx.processURI(uris[i],methods[i],"1.1")<<"\n";
      tx.addRequestHeader("Host","quince.invalid");
      result=tx.processRequestHeaders();break;
     case 2:result=tx.processRequestBody();break;
     case 3:tx.addResponseHeader("Content-Type","text/plain");result=tx.processResponseHeaders(200,"HTTP/1.1");break;
     case 4:result=tx.processResponseBody();break;
     case 5:result=tx.processLogging();break;
    }
    std::cout<<"RETURN\t"<<phase<<"\t"<<result<<"\nCOUNT\t"<<phase<<"\t"<<tx.m_rulesMessages.size()<<"\n";
    int j=0;
    for(const auto &m:tx.m_rulesMessages) {
     std::cout<<"MSG\t"<<phase<<"\t"<<j<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
     std::cout<<"ORIGIN\t"<<phase<<"\t"<<j<<"\t"<<hex(m.m_rule.getFileName())<<"\t"<<m.m_rule.getLineNumber()<<"\n";
     int k=0;for(const auto &tag:m.m_tags)std::cout<<"TAG\t"<<phase<<"\t"<<j<<"\t"<<k++<<"\t"<<hex(tag)<<"\n";
     j++;
    }
   }
  }
 }
}

```
</details>

<details><summary>rust.rs</summary>

```rust
use modsec::{Engine, Header, Request, RuleLabelLookup};
fn hex(s: &str) -> String { s.bytes().map(|b| format!("{b:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    for path in std::fs::read_to_string(&args[1])?.lines() {
        println!("FILE\t{path}");
        let bytes = std::fs::read_to_string(path)?;
        let result = if args[2] == "file" { Engine.load_file(path).map_err(|e| e.to_string()) } else { Engine.load(&bytes).map_err(|e| e.to_string()) };
        let rules = match result {
            Ok(r) => { println!("LOAD\tOK"); r }
            Err(e) => { println!("LOAD\tERR\nERROR\t{}", hex(&e.to_string())); continue; }
        };
        println!("LABEL_LOOKUP\t{:?}", rules.enrolled_declarations().map(|d| {
            let id = d.enrollment.declared_id.unwrap();
            (id, format!("{:?}", rules.rule_label(id)))
        }).collect::<Vec<_>>());
        for (i, (method, uri)) in [("OPTIONS","/pear"),("GET","/pear"),("OPTIONS","/pear"),("POST","/pear"),("HEAD","/quince"),("GET","/quince"),("HEAD","/plum"),("HEAD","/quince")].iter().enumerate() {
            println!("TX\t{i}\t{method}\t{uri}");
            let request_headers = [Header { name:b"Host", value:b"quince.invalid" }];
            let response_headers = [Header { name:b"Content-Type", value:b"text/plain" }];
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes())
                .with_protocol(b"HTTP/1.1").with_headers(&request_headers)
                .with_remote_addr(b"127.0.0.1").with_remote_port(b"2083")
                .with_server_addr(b"127.0.0.1").with_server_port(b"80")
                .with_response_status(200).with_response_protocol(b"HTTP/1.1")
                .with_response_headers(&response_headers));
            for phase in 0..6 {
                let result = match phase {0=>tx.process_connection(),1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
                println!("RETURN\t{phase}\t{result:?}\nCOUNT\t{phase}\t{}",tx.messages().len());
                for (j,m) in tx.messages().iter().enumerate() {
                    match rules.rule_label(m.rule_id) {
                        RuleLabelLookup::Rule(label) => {
                            assert_eq!(label.phase, 1);
                            assert_eq!(label.message, m.message.as_deref());
                            assert_eq!(label.logdata, m.logdata.as_deref());
                            assert_eq!(label.tags, m.tags);
                        }
                        other => panic!("ordinary rule label missing: {other:?}"),
                    }
                    println!("MSG\t{phase}\t{j}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));
                    if let Some(o)=rules.rule_origin(m.rule_id) { println!("ORIGIN\t{phase}\t{j}\t{}\t{}",hex(&o.path().display().to_string()),o.line()); }
                    for (k,tag) in m.tags.iter().enumerate() { println!("TAG\t{phase}\t{j}\t{k}\t{}",hex(tag)); }
                }
            }
        }
    }
    Ok(())
}

```
</details>

<details><summary>materialize.py</summary>

```python
import pathlib,json
p=pathlib.Path('/tmp/t2155')
cases={'original-fresh-closed-cr-next':'SecRuleEngine On\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:213001,phase:1,pass,log,msg:\'citrus\',tag:\'fig\'"\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:213002,phase:1,pass,log,msg:\'date\',logdata:\'raisin\',tag:\'grape\',tag:\'grape\',tag:\'nectarine\'"\rSecRule REQUEST_METHOD "@streq OPTIONS" "id:213003,phase:1,pass,log,msg:\'melon\',tag:\'currant\'"\n'}
spec=[]
for padding,padname in [('', 'none'),(' ', 'space'),('\t','tab'),(' \t','space-tab')]:
 for ending,endname in [('\r','cr'),('\r'*5,'5cr'),('\r\r\n','2crlf'),('\r\n\n\r\r\n','mixed')]:
  spec.append((f'new-{padname}-{endname}-next',padding,ending,'next','closed'))
for ending,name in [('', 'bare'),('\r','cr'),('\r'*5,'5cr'),('\n\r\n\r\r\n','mixed')]:
 spec.append((f'new-eof-{name}',' \t',ending,'eof','closed'))
spec += [
 ('new-lf-neighbor','','\n','next','closed'),
 ('new-crlf-neighbor','','\r\n','next','closed'),
 ('new-open-significant-text','',' \tguava','eof','open'),
 ('new-open-significant-comment','','\n# mango\r\n','eof','open'),
 ('new-open-following-rule','','\r\r\n','next','open'),
 ('new-closed-malformed-following','','\r','malformed','closed'),
 ('new-open-eof-run','','\n\r\r\n','eof','open'),
]
for i,(name,pad,end,following,kind) in enumerate(spec):
 a=315501+i*10; b=a+1;c=a+2
 pre=f'SecRuleEngine On\nSecRule REQUEST_METHOD "@streq HEAD" "id:{a},phase:1,pass,log,msg:\'kumquat{i}\',tag:\'persimmon{i}\'"\r\n'
 middle=f'SecRule REQUEST_URI "@streq /quince" "id:{b},phase:1,pass,log,msg:\'pomelo{i}\',logdata:\'tamarind{i}\',tag:\'lychee{i}\',tag:\'lychee{i}\',tag:\'rambutan{i}'
 middle += ("'" if kind=='closed' else '')+'"'+pad+end
 nxt=f'SecRule REQUEST_METHOD "@streq HEAD" "id:{c},phase:1,pass,log,msg:\'mulberry{i}\',tag:\'gooseberry{i}\'"\n'
 cases[name]=pre+middle+(nxt if following=='next' else 'SecRule fruit\n' if following=='malformed' else '')
for name,s in cases.items():(p/'fixtures'/f'{name}.conf').write_bytes(s.encode('ascii'))
(p/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(p/'manifest').write_text(''.join(str(p/'fixtures'/f'{k}.conf')+'\n' for k in cases))
print('physical configurations',len(cases))

```
</details>

<details><summary>compare.py</summary>

```python
import pathlib,json,collections,re
p=pathlib.Path('/tmp/t2155')
def parse(name,origins=True):
 out={}
 for line in (p/(name+'.raw')).read_text().splitlines():
  tag=line.split('\t')[0]
  if tag=='FILE': key=pathlib.Path(line.split('\t')[1]).stem;out[key]=[]
  if tag in {'LOAD','TX','COUNT','MSG','TAG'} or (origins and tag=='ORIGIN'):out[key].append(line)
 return out
names=['native-file','native-text','rust-file','rust-text']
data={k:parse(k) for k in names}
for k,v in data.items():(p/(k+'.normalized.json')).write_text(json.dumps(v,indent=2)+'\n')
rows=[]
for k in data['native-file']:
 n=data['native-file'][k];r=data['rust-file'][k]
 row=dict(case=k,native_accept='LOAD\tOK' in n,rust_accept='LOAD\tOK' in r,file_equal=n==r,text_equal=parse('native-text',False)[k]==parse('rust-text',False)[k],native_modes_equal=n==data['native-text'][k],rust_modes_equal=parse('rust-file',False)[k]==parse('rust-text',False)[k])
 rows.append(row)
 print(json.dumps(row))
(p/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
def phase1_messages(lines):
 tx=None; out={}
 for line in lines:
  if line.startswith('TX\t'):tx=line.split('\t')[1];out[tx]=[]
  if line.startswith(('MSG\t1\t','TAG\t1\t','ORIGIN\t1\t')):out[tx].append(line)
 return out
with (p/'witnesses.txt').open('w') as f:
 for k in data['native-file']:
  for name in ['native-file','rust-file']:
   f.write(k+' '+name+'\n')
   for tx,msgs in phase1_messages(data[name][k]).items():
    f.write('transaction '+tx+'\n'+'\n'.join(msgs)+'\n')
print('totals',len(rows),'native_accept',sum(x['native_accept'] for x in rows),'rust_accept',sum(x['rust_accept'] for x in rows),'file_equal',sum(x['file_equal'] for x in rows),'text_equal',sum(x['text_equal'] for x in rows))
for name in names:
 lines=(p/(name+'.raw')).read_text().splitlines()
 print(name,'returns',dict(collections.Counter(x for x in lines if x.startswith(('RETURN\t','URI_RETURN\t')))))
inputs=json.loads((p/'inputs.json').read_text())
transactions=[('OPTIONS','/pear'),('GET','/pear'),('OPTIONS','/pear'),('POST','/pear'),('HEAD','/quince'),('GET','/quince'),('HEAD','/plum'),('HEAD','/quince')]
for name in names:
 for key,lines in data[name].items():
  if 'LOAD\tOK' not in lines:continue
  decls=re.findall(r'SecRule REQUEST_(METHOD|URI) "@streq ([^"]+)" "id:(\d+)',inputs[key])
  tx=None
  got={}
  for line in lines:
   fields=line.split('\t')
   if fields[0]=='TX': tx=int(fields[1])
   if fields[0]=='MSG':got.setdefault((tx,int(fields[1])),[]).append(fields[3])
  for tx,(method,uri) in enumerate(transactions):
   expect=[id for var,val,id in decls if (method if var=='METHOD' else uri)==val]
   assert got.get((tx,0),[])==[],(name,key,tx,'phase0')
   for phase in range(1,6):assert got.get((tx,phase),[])==expect,(name,key,tx,phase,expect,got)
assert {x['case'] for x in rows if not x['file_equal']}=={'new-open-significant-text','new-open-significant-comment'}
assert all(x['file_equal']==x['text_equal'] and x['native_modes_equal'] and x['rust_modes_equal'] for x in rows)
for case in ['new-open-significant-text','new-open-significant-comment','new-open-eof-run']:
 suffix=inputs[case].rsplit("tag:'",1)[1].encode('ascii').hex()
 native=phase1_messages(data['native-file'][case])['4']
 assert [x.split('\t')[-1] for x in native if x.startswith('TAG')][-1]==suffix
print('PASS: every accepted source declaration has exact method/URI enrollment witnesses at all applicable phases; repeat and misses verified; residual set and retained open suffix bytes verified')

```
</details>

<details><summary>reproduce.sh</summary>

```bash
#!/usr/bin/env bash
set -euo pipefail
# Restore the source-only evidence package at /tmp/t2155.
# PRODUCT must be an independent source checkout at the asserted integrated main.
PRODUCT=${PRODUCT:-/workspace}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = d0e1cfae0696ec72e3d2fa467a9e14558c858eac
cd "$PRODUCT"
python3 /tmp/t2155/materialize.py
sha256sum -c /tmp/t2155/fixtures-before.sha256
cp /tmp/t2155/rust.rs crates/modsec/examples/t2155_pair.rs
g++ -std=c++17 /tmp/t2155/native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2155/native
for mode in file text; do
 /tmp/t2155/native /tmp/t2155/manifest "$mode" > "/tmp/t2155/native-$mode.raw" 2>"/tmp/t2155/native-$mode.err"
 cargo run --locked -p modsec --example t2155_pair -- /tmp/t2155/manifest "$mode" > "/tmp/t2155/rust-$mode.raw" 2>"/tmp/t2155/rust-$mode-build-run.log"
done
python3 /tmp/t2155/compare.py > /tmp/t2155/comparison.log
sha256sum -c /tmp/t2155/fixtures-before.sha256
cargo test --locked -p modsec --test rule_origin
cargo test --locked -p modsec --test phase1 three_independent_transactions
RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib

```
</details>

Durable complete source-only evidence artifact: **e017351a-29ef-4247-b8bb-a8125a65379e**, SHA-256 **9ce706d897e05c7fe02dd27cd098218a768e9223b410ca6e71fd4f200cf9f5b5**. Includes BOTH final program sources, all 28 shared physical configurations, manifest/hashes, raw + normalized observations, checker/reproducer, Cargo.lock and build/test logs. Immediate pre-analysis raw capture: **903f581c-f5dd-4d94-a5ae-3c6532ec88c6**. Sources above reconstruct all inputs without private artifact access.


<!-- kon-swarm:91033f87e4763bde341827b442a873ca09b117f7bd58153e49e423b41acc9b00 -->