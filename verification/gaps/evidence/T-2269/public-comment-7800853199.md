## Independent executed integrated-main comparison of merged #1085

**Bounded repair confirmed; related residuals remain. Not final acceptance or a review/merge decision.**

I verified actual primary and disposable product checkout HEAD **61a3b14082e88b0c1a035a517f508ce05b31efb5**, before and after execution; primary remained clean. The verified merged PR head is **d8de706e6181995b64479eb7e08b307102d324fc**, task T-2248. Those are different endpoints; this measures integrated main, not an unexecuted branch. I read #1060 public comment **7799799147** in full through read_discussion (no further page), including its exact two reduced witnesses. The previous fd8985703a36639b00572a8df50faf7558b4cf69 results are historical context, not reused executions.

I first located this PR's new **rule_origin::terminal_tag_suffix_cases::open_tag_word_with_final_newline_and_embedded_cr_are_literal**, and inspected checked-in native consumer verification/argument-text-units/native.cpp, then wrote and source-compiled two independent temporary clients. No archived binaries/scripts executed. No product edits, policy/corpus, traffic, intervention calls, instrumentation, adversarial/security testing or credential work.

### Identical-condition experiment
32 new fruit configurations: LF/CRLF x final physical terminator absent/present x 8 shapes: following ordinary word, inline embedded CR word, following-line embedded CR word, no optional word, closed following-rule control, open actual-following-rule control, unknown directive-shaped label text, malformed following SecRule. Plus the two exact public reduced witnesses and three new smaller witnesses = **37 child files**. Shared child/root files, not separately generated client inputs. Root variants are Include alone, Include then a complete ordinary GET pass/log sibling, and Include then malformed SecRule REQUEST_METHOD.

Native modes: direct text (same physical bytes), direct file, local Include, ordered two text loads (comment-only prefix then child), Include+valid sibling, Include+malformed sibling. Rust uses corresponding public APIs plus memory-root Include variants. Ordered text loading is native successive RulesSet.load calls versus Rust load_sources units, not a claim that these APIs have identical implementation. Both receive the same prefix and child bytes in the same order. Each mode starts a fresh ruleset; each ruleset processes five fresh transactions in order: PATCH /guava, GET /guava, PATCH /melon, repeated PATCH /guava, PATCH /apricot. The fifth transaction matches the exact public witnesses.

No request/response headers, no body append calls, empty bodies, HTTP/1.1, 127.0.0.1:12456 to 127.0.0.1:80; response status **200 is input only**, not an observed intervention/status. Connection, URI setup (native processURI URI THEN method THEN version; Rust constructor), request headers, request body, response headers, response body, logging. All public phase returns retained raw, along with cumulative ordered rule messages at each stage: IDs, phase, msg, logdata, duplicate tags with exact hex, file/line origins. Native m_rulesMessages uses installed rule_message.h; Rust messages()/message_contexts(). Phase integer alone is never called an outcome.

### Actual paired observations
**222 paired mode records:** 80 accept/accept with equal ordered message bytes and normalized phase returns, 47 reject/reject, **85 native accepts/Rust rejects, 10 native rejects/Rust accepts**. Thus 127 agree within measured projections, 95 differ in admission. No message differences were observed where both accepted; file/Include origins agree on common accepted inputs. 825 actual native transactions; Rust's paired plus memory-only modes executed 615. Native returns were 1, Rust Ok(Continue); raw representations are preserved. Rejections are NOT executed transactions.

Direct text/file/Include/ordered-prefix each: 19 accept/accept, 4 reject/reject, 14 native-only accepts. Include+valid sibling: 4 accept/accept, 23 reject/reject, 10 Rust-only accepts. Include+malformed sibling: 8 reject/reject, 29 native-only accepts. The 37x3 file/memory-root Rust admission/message/origin/phase projections agree. Native has no claimed counterpart for Rust memory-root path/origin API.

Known-answer checks independently validated 5675 accepted transaction/stage snapshots in the direct, Include and ordered-prefix modes: independent method and URI predicates distinguish hits/misses; repeated PATCH reproduces the first transaction; phase-1 TX assignment is observed by phase-2 926403 with exact guava logdata; closed following GET rule 926404 remains live. This checks native URI argument order and actual effects rather than accepting equal empty output. Boundary modes retain all raw records and were compared, but were not included in that independent expected-ID checker.

### Repair confirmed, exact public bytes
Both exact reduced public fixtures now accept in every direct and Include mode; matching fifth transaction really logs 86242:
- public-word direct tag: **706170617961220a72616d627574616e0a**; Include adds **0a**.
- public-cr direct tag: **706170617961222072616d0d627574616e**; Include adds **0a**.

New ordinary final word also agrees: LF direct final tag apricot" LF clementine LF = **61707269636f74220a636c656d656e74696e650a**; CRLF counterpart **61707269636f74220d0a636c656d656e74696e650d0a**. Include appends another LF in BOTH clients. Inline embedded CR clem CR entine, no final newline, agrees at **61707269636f742220636c656d0d656e74696e65**. Closed controls preserve duplicate lime tags and the executable following GET rule; actual complete following-rule open controls reject in both. No optional-word controls distinguish physical terminators from embedded CR; raw fixtures retain every byte.

### Actionable residuals (not proved newly introduced by #1085)
**1. Embedded CR in the following physical word still differs.** Exact minimized shared file minimal-cr-line.conf, expressed with escapes (LF and CR are literal bytes, final LF present):
    SecRuleEngine On\n
    SecRule REQUEST_URI "@streq /guava" "id:926402,phase:1,pass,log,msg:'lychee',tag:'apricot"\n
    clem\rentine\n
Native accepts and matching PATCH/GET /guava actually logs 926402, msg lychee, retained tag **61707269636f74220a636c656d0d656e74696e650a**. Rust rejects Syntax line 3 column 1 byte 108. Direct file/text, local Include and ordered-prefix reproduce it; Include native adds LF. The larger matrix confirms LF/CRLF prefix framing with/without final terminator. In contrast inline embedded CR and a following word WITHOUT embedded CR accept in both. This discriminates a remaining suffix-word composition gap rather than re-reporting the repaired public inline case.

**2. Following malformed/unknown declaration-shaped bytes can be retained by native.** minimal-malformed.conf is the same two-record prefix, followed by literal LF SecRule REQUEST_METHOD LF (no extra rule). Native accepts and logs 926402 with final tag **61707269636f74220a53656352756c6520524551554553545f4d4554484f440a**. Rust rejects Syntax at physical line 3 column 23 byte 130. Unknown SecFruit kiwi label text likewise accepts natively but rejects in Rust. These are native-observed label bytes, NOT a claim those lines become effective directives. A genuine complete following rule is a distinct reject/reject control.

**3. Shared Include boundary distinguishes admission in BOTH directions.** minimal-cr-inline.conf ends with tag literal apricot" clem CR entine, no newline. On its own it accepts in both. Shared minimal-cr-inline.goodroot:
    Include /tmp/probe2264/minimal-cr-inline.conf
    SecRule REQUEST_METHOD "@streq GET" "id:926405,phase:1,pass,log,msg:'guava',tag:'date'"
Native rejects with actual parser message “Expecting an action, got: guava',tag:'date'” (root line 1 column 134). Rust accepts, logging 926402 with tag **61707269636f742220636c656d0d656e74696e650a** on /guava, and additionally 926405 on GET. Conversely minimal-cr-inline.badroot replaces the complete sibling by SecRule REQUEST_METHOD LF: native accepts and logs 926402 retaining **61707269636f742220636c656d0d656e74696e650a53656352756c6520524551554553545f4d4554484f440a**; Rust rejects at root line 2 column 23 byte 68. Full matrix has these boundary variants. Do not generalize child EOF conformance to containing-source boundaries.

These findings should remain in terminal-tag-literal-001 or a linked source-boundary record until root cause is assessed. No parser-internal theory, new-regression causality, or universal rejection guarantee is inferred. This read-only task did not edit the gap index or add permanent tests.

### Separate commands and reproducibility
At fixed main, default features, cached disposable scratch, ordinary Cargo networking (NOT offline), unchanged lockfile:
- c++ -std=c++17 -O0 native.cpp $(pkg-config --cflags --libs modsecurity) -o native: passed.
- cargo run --locked -p modsec --example fruit2264 -- /tmp/probe2264: passed. Initial temporary Rust consumer failed type checking due to heterogeneous error types; fixed only the uncommitted example by mapping errors, preserved initial failure log, then executed successfully. Not an engine failure.
- RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib: passed.
- cargo test --locked -p modsec --test rule_origin --test memory_include: **26 + 9 passed**, none filtered; new named test ran.
- cargo test --locked -p modsec --test phase1 three_independent_transactions: **1 passed**, 101 filtered.
- Clippy, formatting, workspace-wide tests: **NOT RUN** here; no outcomes claimed.

rustc 1.100.1 (20ddd0171), Cargo 1.100.1 (3acc79c0c), C++ Debian 14.2.0, installed pkg-config 3.0.17, runtime ModSecurity v3.0.17 (Linux), /usr/local/lib/libmodsecurity.so.3. Official archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 matches Appendix A. Original installed native library, no patch/instrumentation; relevant native component macros retained in native-features.txt (initial config.h lookup corrected to src/config.h). No production native dependency introduced. No new dependencies/licenses/advisories are being admitted.

Normalize only native success 1 to Rust Ok(Continue) and omit native URI setup when comparing phase calls (Rust request construction equivalent). Preserve raw native URI return. Memory-text origins are API-specific: native missing-reference sentinel versus absent Rust origin, so excluded from text-origin equivalence, not falsified. IDs/order/phase/tag/msg/data bytes are NOT normalized. Public raw logs include parser reasons and origins. No status queried or inferred.

Scope omissions: audit/error sink delivery, intervention/disruptive behavior, captures, persistent collections, arbitrary language, official suites/CRS, random quotas, performance, unsafe audit, broader acceptance. Success means only these measured public projections, not complete compatibility or safety proof. No public fixture access issue occurred. Only explicitly allowed offline synthetic pass/log fruit inputs used. Commands and fixtures remain independently reproducible from source, no archived executable needed.


Evidence archive **6c4ac3b3-b110-4061-8d7d-c1a53f4d905d**, SHA256 **7ef898f876b918da28ba57f4af44bb3eba4a30c8385ac0e34a88ec7778f1af79**; local `/tmp/probe2264-final.tar.gz`. Contains BOTH final programs, all physical shared files, raw/normalized observations, source-only reproduction, commands, lockfile and build/test logs. Immediate source/raw capture: 244ca188-b45f-4192-8303-92eec0a47d8c. No binary or full environment dump. Below are public reconstruction sources to avoid dependence on private artifact access. Create `/tmp/probe2264`, save these files, run generate.py once to generate the shared fixtures, hash them with `sha256sum /tmp/probe2264/*.conf /tmp/probe2264/*.root /tmp/probe2264/*.goodroot /tmp/probe2264/*.badroot > /tmp/probe2264/fixtures.sha256`, then execute reproduce.sh with PRODUCT set to the pinned disposable checkout. Fixture generation is not client-specific.

<details><summary>native.cpp</summary>

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
std::string read(std::string p){std::ifstream f(p,std::ios::binary);return {std::istreambuf_iterator<char>(f),{}};}
std::string hex(std::string s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(int)c;return o.str();}
int main(int argc,char**argv){
 if(argc!=2)return 2;std::string dir=argv[1];modsecurity::ModSecurity engine;std::cerr<<engine.whoAmI()<<"\n";
 std::ifstream list(dir+"/cases.txt");std::string name;
 while(std::getline(list,name))for(std::string mode:{"text","file","include","split","after_good","after_bad"}){
 std::cout<<"CASE\t"<<name<<"\t"<<mode<<"\n";modsecurity::RulesSet rules;
 std::string path=dir+"/"+name+(mode=="after_good"?".goodroot":mode=="after_bad"?".badroot":mode=="include"?".root":".conf"),s=read(path);
 int loaded;
 if(mode=="split"){loaded=rules.load(read(dir+"/prefix.conf").c_str());if(loaded>=0)loaded=rules.load(s.c_str());}
 else loaded=mode=="text"?rules.load(s.c_str()):rules.loadFromUri(path.c_str());
 std::cout<<"LOAD\t"<<(loaded<0?"ERR":"OK")<<"\t"<<loaded<<"\n";
 if(loaded<0){std::cout<<"ERROR\t"<<hex(rules.getParserError())<<"\n";continue;}
 int i=0;for(auto input:{std::make_pair("PATCH","/guava"),std::make_pair("GET","/guava"),std::make_pair("PATCH","/melon"),std::make_pair("PATCH","/guava"),std::make_pair("PATCH","/apricot")}){
 modsecurity::Transaction tx(&engine,&rules,nullptr);std::cout<<"TX\t"<<i++<<"\t"<<input.first<<"\t"<<input.second<<"\n";
 std::cout<<"CALL\tconnection\t"<<tx.processConnection("127.0.0.1",12456,"127.0.0.1",80)<<"\n";
 std::cout<<"CALL\turi\t"<<tx.processURI(input.second,input.first,"1.1")<<"\n";
 auto observe=[&](std::string stage,int result){std::cout<<"CALL\t"<<stage<<"\t"<<result<<"\n";
 for(auto &m:tx.m_rulesMessages){std::cout<<"MSG\t"<<stage<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.getPhase()<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool sep=false;for(auto &t:m.m_tags){if(sep)std::cout<<",";sep=true;std::cout<<hex(t);}std::cout<<"\t"<<hex(m.m_rule.getFileName())<<"\t"<<m.m_rule.getLineNumber()<<"\n";}};
 observe("request_headers",tx.processRequestHeaders());observe("request_body",tx.processRequestBody());
 observe("response_headers",tx.processResponseHeaders(200,"HTTP/1.1"));observe("response_body",tx.processResponseBody());observe("logging",tx.processLogging());
 }}}

```
</details>

<details><summary>rust.rs</summary>

```rust
use modsec::{Engine,Request,ConfigSource};
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let dir=std::env::args().nth(1).ok_or("directory required")?;
 for name in std::fs::read_to_string(format!("{dir}/cases.txt"))?.lines(){
 for mode in ["text","file","include","split","memory_include","after_good","after_bad","memory_after_good","memory_after_bad"]{
 println!("CASE\t{name}\t{mode}");
 let path=std::path::PathBuf::from(format!("{dir}/{name}{}",if mode.contains("after_good"){".goodroot"}else if mode.contains("after_bad"){".badroot"}else if mode=="include"||mode=="memory_include"{".root"}else{".conf"}));
 let s=std::fs::read_to_string(&path)?;
 let prefix=std::fs::read_to_string(format!("{dir}/prefix.conf"))?;
 let result=match mode{
 "text"=>Engine.load(&s).map_err(|e|format!("{e:?}")),
 "file"|"include"|"after_good"|"after_bad"=>Engine.load_file(&path).map_err(|e|format!("{e:?}")),
 "memory_include"|"memory_after_good"|"memory_after_bad"=>Engine.load_with_source_and_includes(&s,&path).map_err(|e|format!("{e:?}")),
 _=>Engine.load_sources(&[ConfigSource::new(format!("{dir}/prefix.conf"),&prefix),ConfigSource::new(&path,&s)]).map_err(|e|format!("{e:?}"))};
 let rules=match result{Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR");println!("ERROR\t{}",hex(format!("{e:?}").as_bytes()));continue}};
 for (i,(method,uri)) in [("PATCH","/guava"),("GET","/guava"),("PATCH","/melon"),("PATCH","/guava"),("PATCH","/apricot")].into_iter().enumerate(){
 println!("TX\t{i}\t{method}\t{uri}");
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12456").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
 println!("CALL\tconnection\t{:?}",tx.process_connection());
 for stage in ["request_headers","request_body","response_headers","response_body","logging"]{
 let result=match stage{"request_headers"=>tx.process_request_headers(),"request_body"=>tx.process_request_body(),"response_headers"=>{tx.attach_response_headers(&[])?;tx.attach_response_status(200)?;tx.attach_response_protocol(b"HTTP/1.1")?;tx.process_response_headers()},"response_body"=>tx.process_response_body(),_=>tx.process_logging()};
 println!("CALL\t{stage}\t{result:?}");
 for(m,c)in tx.messages().iter().zip(tx.message_contexts()){
 let tags=m.tags.iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>().join(",");
 let(p,l)=c.origin.as_ref().map(|o|(hex(o.path.to_string_lossy().as_bytes()),o.line)).unwrap_or_default();
 println!("MSG\t{stage}\t{}\t{}\t{}\t{}\t{tags}\t{p}\t{l}",m.rule_id,c.phase,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));
 }
 }
 }
 }
 }
 Ok(())
}

```
</details>

<details><summary>generate.py</summary>

```python
from pathlib import Path
p=Path('/tmp/probe2264')
names=[]
base="""SecRuleEngine On
SecRule REQUEST_METHOD "@streq PATCH" "id:926401,phase:1,pass,log,msg:'mandarin',tag:'date'"
SecRule TX.fruit "@streq guava" "id:926403,phase:2,pass,log,msg:'mango',logdata:'%{TX.fruit}',tag:'fig'"
SecRule REQUEST_URI "@streq /guava" "id:926402,phase:1,pass,log,msg:'lychee',logdata:'pear',setvar:'tx.fruit=guava',tag:'lime',tag:'lime',tag:'apricot"""
# TX selector uses colon, keeping actual rules ordinary and supported.
base=base.replace('TX.fruit "@','TX:fruit "@')
following='SecRule REQUEST_METHOD "@streq GET" "id:926404,phase:1,pass,log,msg:\'plum\',tag:\'kiwi\'"'
for e,el in [('\n','lf'),('\r\n','crlf')]:
 for end,en in [('', 'noeol'),(e,'eol')]:
  for shape,tail in [('word','"'+e+'clementine'),('crword','" clem\rentine'),('crlineword','"'+e+'clem\rentine'),('none','"'),('closed',"\'"+'"'+e+following),('next','"'+e+following),('invalid','"'+e+'SecFruit kiwi'),('malformed','"'+e+'SecRule REQUEST_METHOD')]:
   n=f'{el}-{en}-{shape}';names.append(n)
   (p/(n+'.conf')).write_bytes((base.replace('\n',e)+tail+end).encode())
   (p/(n+'.root')).write_bytes((f'Include {p}/{n}.conf\n').encode())
# Exact reduced public witnesses from #7799799147.
w='SecRuleEngine On\nSecRule REQUEST_URI "@streq /apricot" "id:86242,phase:1,pass,log,msg:\'persimmon\',tag:\'papaya'
for n,tail in [('public-word','"\nrambutan\n'),('public-cr','" ram\rbutan')]:
 names.append(n);(p/(n+'.conf')).write_bytes((w+tail).encode());(p/(n+'.root')).write_text(f'Include {p}/{n}.conf\n')
(p/'cases.txt').write_text('\n'.join(names)+'\n')
(p/'prefix.conf').write_bytes(b'# kiwi\n')
(p/'inputs.tsv').write_text('PATCH\t/guava\nGET\t/guava\nPATCH\t/melon\nPATCH\t/guava\n')

for n in names:
 (p/(n+'.goodroot')).write_text(f'Include {p}/{n}.conf\nSecRule REQUEST_METHOD "@streq GET" "id:926405,phase:1,pass,log,msg:\'guava\',tag:\'date\'"\n')
 (p/(n+'.badroot')).write_text(f'Include {p}/{n}.conf\nSecRule REQUEST_METHOD\n')

w='SecRuleEngine On\nSecRule REQUEST_URI "@streq /guava" "id:926402,phase:1,pass,log,msg:\'lychee\',tag:\'apricot'
for n,tail in [('minimal-cr-line','"\nclem\rentine\n'),('minimal-malformed','"\nSecRule REQUEST_METHOD\n'),('minimal-cr-inline','" clem\rentine')]:
 names.append(n)
 (p/(n+'.conf')).write_bytes((w+tail).encode())
 (p/(n+'.root')).write_text(f'Include {p}/{n}.conf\n')
 (p/(n+'.goodroot')).write_text(f'Include {p}/{n}.conf\nSecRule REQUEST_METHOD "@streq GET" "id:926405,phase:1,pass,log,msg:\'guava\',tag:\'date\'"\n')
 (p/(n+'.badroot')).write_text(f'Include {p}/{n}.conf\nSecRule REQUEST_METHOD\n')
(p/'cases.txt').write_text('\n'.join(names)+'\n')

```
</details>

<details><summary>compare.py</summary>

```python
import json
from pathlib import Path
from collections import Counter
p=Path('/tmp/probe2264')
def parse(file):
 out={};tx=None
 for line in (p/file).read_text().splitlines():
  a=line.split('\t')
  if a[0]=='CASE': cur=out.setdefault(tuple(a[1:]),{'messages':[],'calls':[],'origins':[]});tx=None
  elif a[0]=='LOAD':cur['load']=a[1]
  elif a[0]=='ERROR':cur['error_hex']=a[1]
  elif a[0]=='TX':tx=a[1]
  elif a[0]=='CALL':cur['calls'].append([tx]+a[1:])
  elif a[0]=='MSG':
   cur['messages'].append([tx]+a[1:7]);cur['origins'].append([tx]+a[1:3]+a[7:])
 return out
n,r=parse('native.raw'),parse('rust.raw')
summary=[]
for key,a in n.items():
 b=r[key];diff=[]
 if a['load']!=b['load']:diff.append('admission')
 if a['load']==b['load']=='OK':
  if a['messages']!=b['messages']:diff.append('messages')
  nc=[[t,s, 'OK' if v=='1' else v]for t,s,v in a['calls']if s!='uri']
  rc=[[t,s, 'OK' if v=='Ok(Continue)' else v]for t,s,v in b['calls']]
  if nc!=rc:diff.append('calls')
  if key[1]in ['file','include'] and a['origins']!=b['origins']:diff.append('origins')
 summary.append([*key,a['load'],b['load'],','.join(diff) or 'equal'])
(p/'normalized.json').write_text(json.dumps({'native':{str(k):v for k,v in n.items()},'rust':{str(k):v for k,v in r.items()},'summary':summary},indent=2))
(p/'summary.tsv').write_text('\n'.join('\t'.join(x)for x in summary)+'\n')
print('pair',Counter(x[-1]for x in summary),'native',Counter(v['load']for v in n.values()),'rust',Counter(v['load']for v in r.values()))
for x in summary:
 if x[-1]!='equal': print(*x,sep='\t')
print('Representative first matching public messages:')
for name in ['lf-eol-word','crlf-eol-word','lf-noeol-crword','crlf-eol-crlineword','public-word','public-cr','lf-eol-invalid']:
 for mode in ['text','include']:
  for who,d in [('native',n),('rust',r)]:
   c=d[(name,mode)]; print(name,mode,who,c['load'],next((m for m in c['messages']if m[1]=='request_headers' and m[2]in ['926402','86242']),None))

```
</details>

<details><summary>validate.py</summary>

```python
import json,ast
from pathlib import Path
p=Path('/tmp/probe2264')
d=json.loads((p/'normalized.json').read_text())
count=0
for engine in ['native','rust']:
 for key,v in d[engine].items():
  name,mode=ast.literal_eval(key)
  # Known answers on direct, Include and ordered-prefix loads only.
  if mode not in ['text','file','include','split','memory_include'] or v['load']!='OK':continue
  source=(p/(name+'.conf')).read_bytes()
  public=name.startswith('public')
  minimal=name.startswith('minimal')
  for tx,(method,uri) in enumerate([('PATCH','/guava'),('GET','/guava'),('PATCH','/melon'),('PATCH','/guava'),('PATCH','/apricot')]):
   ids=[]
   if public:
    if uri=='/apricot':ids=['86242']
   elif minimal:
    if uri=='/guava':ids=['926402']
   else:
    if method=='PATCH':ids.append('926401')
    if uri=='/guava':ids.append('926402')
    if name.endswith('-closed') and method=='GET':ids.append('926404')
   for stage in ['request_headers','request_body','response_headers','response_body','logging']:
    expected=ids+(['926403'] if not(public or minimal) and uri=='/guava' and stage!='request_headers' else [])
    actual=[m[2] for m in v['messages'] if m[0]==str(tx) and m[1]==stage]
    assert actual==expected,(engine,name,mode,tx,stage,actual,expected)
    if '926403' in actual:
     assert [m[5] for m in v['messages'] if m[0]==str(tx) and m[1]==stage and m[2]=='926403']==['6775617661']
    count+=1
 for key,v in d[engine].items():
  for tx,stage,result in v['calls']:
   assert result==('1' if engine=='native' else 'Ok(Continue)'),(engine,key,stage,result)
for key,v in d['rust'].items():
 name,mode=ast.literal_eval(key)
 mapping={'include':'memory_include','after_good':'memory_after_good','after_bad':'memory_after_bad'}
 if mode in mapping:
  other=d['rust'][str((name,mapping[mode]))]
  assert v['load']==other['load'] and v['messages']==other['messages'] and v['calls']==other['calls'] and v['origins']==other['origins'],(key,'memory/file difference')
print(f'Known-answer ordered IDs and TX data verified on {count} accepted transaction-stage snapshots; all native returns 1/Rust Ok(Continue). File/memory Include projections equivalent for 111 configuration-root combinations.')

```
</details>

<details><summary>reproduce.sh</summary>

```bash
#!/usr/bin/env bash
set -euo pipefail
# Source-only evidence must be unpacked to /tmp/probe2264.
# PRODUCT is a fresh disposable product checkout, never a production working tree.
PRODUCT=${PRODUCT:-/workspace}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = 61a3b14082e88b0c1a035a517f508ce05b31efb5
cd "$PRODUCT"
sha256sum -c /tmp/probe2264/fixtures.sha256 > /tmp/probe2264/hash-check.log
cp /tmp/probe2264/rust.rs crates/modsec/examples/fruit2264.rs
c++ -std=c++17 -O0 /tmp/probe2264/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe2264/native > /tmp/probe2264/native-build.log 2>&1
/tmp/probe2264/native /tmp/probe2264 > /tmp/probe2264/native.raw 2>/tmp/probe2264/native.stderr
cargo run --locked -p modsec --example fruit2264 -- /tmp/probe2264 > /tmp/probe2264/rust.raw 2>/tmp/probe2264/rust-build.log
python3 /tmp/probe2264/compare.py > /tmp/probe2264/comparison.log
python3 /tmp/probe2264/validate.py > /tmp/probe2264/validation.log
sha256sum -c /tmp/probe2264/fixtures.sha256 >> /tmp/probe2264/hash-check.log

```
</details>


<!-- kon-swarm:5739b4809d6256230ed52eafbc19a8050e376c0d66435618324af6f7fbd0e4eb -->