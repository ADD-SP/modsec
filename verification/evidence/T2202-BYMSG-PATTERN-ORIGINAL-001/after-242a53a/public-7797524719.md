# Independent fixed-main paired comparison after PR #1040

**Measured product HEAD: `436330bddddcc8e51d81e1ab00a3e4b8f81ba377`.** Printed and verified by `git rev-parse HEAD` in primary and both scratch checkouts; task T-2193 workspace.base agrees. Merged PR #1040 head, separately verified by read_pr: `ba948506d7ac0ff1383c786a27b1d6f6a01715db` (owning task T-2122). This measures integrated main, not the standalone PR head or its historical author checkpoints. Primary remains clean; no product edits, commits, dependency changes, instrumentation, intervention calls, archived executables or external traffic.

I located `chained_rules::query_candidate_effects::positive_pattern_selected_query_chain_updates_later_tx_state` and inspected a checked-in native source (`verification/reference-regression/rule-member-count-native.cpp`), then wrote independent small Rust/C++ consumers rather than importing a client template. Additional read-only checkouts printed T-2092=`86cb42fe4abb05f899a0422e69c1f02f00196129`, T-2122=the PR head above. Read complete public #1026 discussion including #7793216063, and #1040 superseding provenance/scope comments plus #7797235245. That earlier automatic-composition test is not native paired evidence and is not relabeled here. I did not rerun historical BEFORE endpoints.

## Actual observations

**14 shared physical rule files, 75 fresh transactions per engine per run; 216 native / 206 Rust ordered retained messages. All 28 client executions per run exited zero; all 14 loads accepted on each side. 11/14 full ordered projected streams agree, three differ below.** Repeated all 14 in a second `clean=true`, non-preheated container with a fresh locked Cargo source build and freshly compiled C++ client. All **28 per-engine OBS streams and 28 public return/load/input/version streams** repeat exactly (56/56 per-file checks). Physical files differ across containers; within each pair BOTH consumers opened the same absolute rule file and input TSV. No separate rule generation per engine. Runner hashes both before and after each pair. Final sources, actual shared files, argv, raw stdout/stderr, projections, differences and clean comparison are retained.

| Configuration | Native / Rust message rows | Ordered equality |
|---|---:|---|
| public_pattern | 6 / 6 | yes |
| public_literal | 6 / 6 | yes |
| public_miss | 0 / 0 | yes |
| new_pattern | 31 / 31 | yes |
| new_literal | 28 / 28 | yes |
| new_suffix | 30 / 30 | yes |
| new_addition (ById pattern addition to chain) | 31 / 31 | yes, this fixture only |
| new_addition_literal | 31 / 31 | yes, this fixture only |
| candidate_pattern | 10 / 6 | **no** |
| candidate_literal | 8 / 8 | yes |
| count | 7 / 2 | **no** |
| target_noaddition | 8 / 8 | yes |
| target_literaladdition | 10 / 10 | yes |
| target_addition (ByMsg literal addition to ordinary pattern rule) | 10 / 9 | **no** |

### Bounded selection confirmation, with new positive and negative inputs

Public `public_pattern.conf` is reconstructed verbatim rule text from #1026 #7793216063, with its stated URI/method sequence NECTARINE/MANGO/NECTARINE. Both emit 211530/211531 in headers and 211532 in body for transactions 0/2, none for transaction 1. Literal selector agrees; public recipe's LYCHEE-operator miss emits no events. This independently confirms the public basket counterexample no longer reproduces at measured integrated main; it is not independent evidence of the historical improvement magnitude.

New independent names/values use `hamper_37=QUINCE&hamper_82=DAMSON`, not the author's basket/MANGO cases. With `ARGS_GET:/^hamper_/`, transaction 0 actually emits headers **219300,219301,219303,219304,219305**, then body **219306** carrying `GET|DAMSON` on BOTH. The next-rule gate 219304 actually reads `GET`; later 219306 reads the chain assignment and simple-rule assignment. Negative transaction 1 (`hamper_37=FIG&hamper_82=DAMSON`) has only headers 219300/219301/219305 and body 219306=`seed|DAMSON`; unrelated `other_37=QUINCE` has only method/URI controls and body `seed|empty`. No stale chain state leaks. Repeated identical key in both value orders, then the original positive repeated as the last fresh transaction, also agrees. Literal and `_37$` suffix fixtures agree on their respective selected sets; literal intentionally selects fewer members. Initial TX state is reset by the same SecAction in both.

Known-answer controls are real rules: 219300 matches GET and 219301 matches REQUEST_URI beginning `/orchard?` for all six new transactions in both clients. Native processURI is called with **URI, method, version** (not swapped). Ordered invocations: connection, URI setup (native; Rust Request construction supplies URI/method), request headers, request body. Protocol HTTP/1.1, loopback addresses, ports 15321/8080, no request headers and no request body, same configuration reused across fresh transactions. Neither client supplies response headers/body or calls response phases; those are omitted on BOTH.

### Separate bounded candidate-effects residual

`candidate_pattern.conf` is one new candidate-effects control, distinct from selection-only success. For transaction 0, native emits 219321 and then 219322=`2|1|seed-QUINCE-DAMSON|DAMSON`; Rust emits no 219321 and 219322=`1|0|seed-QUINCE|DAMSON`. Reversed repeated-key transaction 4 gives native `2|1|seed-DAMSON-QUINCE|QUINCE`, Rust `1|0|seed-DAMSON|QUINCE`. Single matching-member transaction 1 and unrelated transaction 2 agree. Exact-key `candidate_literal` agrees 8/8 rows. This is public later-rule state/message evidence, not an inference about internal ordering. It is consistent with, but does not root-cause or close, the existing candidate-effect omissions in `ARGS-GET-NAMED-PATTERN-001` and `ARGS-QUERY-NAME-PATTERN-001`. Only one such pattern control was selected; the three historical candidate variants were NOT all re-executed.

### Separate pattern-count residual

`count.conf`: native emits **219330 count-two 2** on transactions 0/1/3/4/5; Rust never emits 219330. Exact named-count rule **219331** emits `2` on repeated-key transactions 3/4 in BOTH. Actual ordered totals are native 7, Rust 2; unrelated transaction 2 emits none in BOTH. This is one bounded count-pattern control, not part of ordinary positive selection closure. It maps to the explicit count-pattern omission in the same two existing gap records. No broad count-semantics conclusion.

### Newly observed #938 interaction: original pattern candidate disappears with a ByMsg addition

This is **new integrated observation T2193-BYMSG-PATTERN-ORIGINAL-001**, not an assertion that #938 promised pattern combinations (its public scope expressly excludes patterns/chains/counts). The actual #938 operation is `SecRuleUpdateTargetByMsg`, tested here on an ordinary NONCHAIN pass/log rule with an original pattern selector and one added exact member. The two earlier ById fixtures are only neighboring controls and are not presented as evidence for #938.

Shared `target_addition.conf` (complete):

```apache
SecRuleEngine On
SecAction "id:219340,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=empty"
SecRule ARGS_GET:/^hamper_/ "@streq DAMSON" "id:219341,phase:1,pass,log,msg:'fruit-label',setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR}"
SecRule TX:saved "@rx .+" "id:219342,phase:2,pass,log,msg:'target-witness',logdata:'%{TX.hits}|%{TX.saved}'"
SecRuleUpdateTargetByMsg "fruit-label" "ARGS_GET:extra"
```

- Original-only URI `/orchard?hamper_37=DAMSON`: native logs 219341 then body 219342=`1|DAMSON`; Rust lacks 219341 and body is **`0|empty`**.
- Added-only `/orchard?extra=DAMSON`: both log 219341 then 219342=`1|DAMSON` (also repeats on final fresh transaction).
- Both `/orchard?hamper_37=DAMSON&extra=DAMSON`: native body 219342=`2|DAMSON`; Rust **`1|DAMSON`**.
- Neither/irrelevant fields: both body `0|empty`.
- Remove only the update directive (`target_noaddition`): original pattern positive works on BOTH; 8/8 rows agree.
- Change only original selector to `ARGS_GET:hamper_37` while retaining update (`target_literaladdition`): 10/10 agree, including `2|DAMSON` for both members.

All three configurations load successfully on both engines; no unavailable native result is inferred. Clean-container source replay reproduces these same rows. Follow-up is to retain the original selected candidate when applying the addition, and add a grouped regression in the existing target-update suite after diagnosis; **no root-cause claim and no production fix here**. This observation remains open, not silently folded into the known candidate/count omissions. Read-only comparison permission did not include updating the Git gap registry; final evidence permanently retains the counterexample for an authorized follow-up.

## Results, normalization, environment, and omissions

Raw public phase returns are retained, not mistaken for behavior: native 300 returns are `1` (connection, URI, headers, body); Rust 225 are `Continue` (connection, headers, body). Both have 75 transactions. No intervention/status API is called, so **intervention/status is NOT measured and NOT called a pass**. `OBS` projects transaction index, stage, rule ID, message and logdata, in emitted order, without sorting, transaction merging or payload rewriting. Raw Rust Debug messages and native public `m_rulesMessages` / `rule_message.h` `m.log()` records are preserved; timestamps/engine prose are not text-equated. No comprehensive audit/error sink or every native message metadata field comparison. Capture effects are observed only where later rule logdata makes them public.

Reference: installed unmodified `/usr/local` ModSecurity **3.0.17**, confirmed by pkg-config and runtime `whoAmI()`; source `/opt/modsecurity-3.0.17`, official tar SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Linked installed library SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`. Rust 1.100.1 (20ddd0171), Cargo 1.100.1, C++ Debian 14.2.0-19. Cargo.lock SHA-256 `0ed6d49e6f7b7a7e2a19a02d8130f281ad7a87d8278fde1d1d37f7def6843140`. `native-build-settings.txt` records available configure feature macros and pkg-config compile/link options. Initial optional config-header lookup used wrong path and failed; corrected to `src/config.h`. No archived native executable was used. No source patch or instrumentation.

Checks on measured revision, separately tracked:
- Source Rust consumer build `cargo build --locked -p modsec --example t2193_pair`: passed in routine scratch and clean=true scratch; ordinary locked dependency resolution, NOT offline. This compiles affected engine and client, not a warnings-as-errors/all-target production check.
- Native consumer source build `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`: passed in both.
- Paired runs: all loads/processes successful, **11/14 stream equalities pass; three fail as retained**, not an all-pass report.
- `cargo test --locked -p modsec --test chained_rules query_candidate_effects`: **4 passed**, 33 filtered, named new regression actually ran (routine scratch).
- `cargo test --locked -p modsec --test phase1`: **99 passed**, including existing first-version behavior regression scope (routine scratch).
- Clean repeat: source clients rebuilt, all 14 paired; not a second integration-test run.
- Initial optional `diff --include` invocation failed with unsupported option (exit 2); replaced by successful explicit Python per-file comparison, final 56/56. Does not invalidate earlier builds/runs.
- Clippy, formatting, `-D warnings` production build, full workspace tests, official/CRS suites, randomness, Safety/performance tests: **not run** in this read-only targeted study. No product changes need formatting or unsafe review.

Residual scope: no ARGS_POST, request/response headers, request bodies, response phases, persistence, exclusions, arbitrary transformations, multiMatch corpus, all #1023/#1033 controls, all 28 historical fixtures, or full §5.3 observable surface. #1026's public query positive/literal/miss subset was executed, not its unrelated TX capture matrix. No TX four-forward gap closure. No attack/security/policy corpus, credential work, live traffic or internals probing. Finite FAST §5.1 evidence only, **not final acceptance**, merge approval, or claim of general feature-combination support.

## Durable evidence and source-only reproduction

- Routine final source/raw archive: artifact `bdcf146c-1a17-4952-82f7-4fa0b45357b6`, SHA-256 `3c39ed09339655786ca66a48d11dfbe790180fe2e068cc71b6499c66d6324d51`.
- Clean final source/raw archive: artifact `555f2f9c-fc5c-4579-b3cb-04d1b3f312f2`, SHA-256 `e9fe661c275bd726c73fa1301d2325aef324929f6dd72301598a6026e19b1a88`.
- Public source comment #7793216063 retained as artifact `43387f85-4611-41b8-89f6-b0a1224300f4`; earlier composition #7797235245 separately retained as `09aea72e-1420-4dd9-971c-bb092bf567a0`.
- Final report, both full evidence directories, and final cross-container comparison also retained in a combined source-only evidence artifact. The raw directories are final 14-fixture observations; append-only command logs also retain earlier executions. No executable is in any archive.

In an isolated clean checkout of measured main, restore a retained `t2193/` source-evidence directory at `/tmp/t2193`:

```sh
test "$(git rev-parse HEAD)" = 436330bddddcc8e51d81e1ab00a3e4b8f81ba377
cp /tmp/t2193/client.rs crates/modsec/examples/t2193_pair.rs
c++ -std=c++17 /tmp/t2193/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2193/native
cargo build --locked -p modsec --example t2193_pair
# Both open ONE file, and the SAME ordered input TSV:
cargo run --locked -p modsec --example t2193_pair -- /tmp/t2193/fixtures/target_addition.conf /tmp/t2193/fixtures/target.tsv
/tmp/t2193/native /tmp/t2193/fixtures/target_addition.conf /tmp/t2193/fixtures/target.tsv
# Same for target_noaddition and target_literaladdition; run.py repeats all 14.
python3 /tmp/t2193/run.py
```

Full final public executable sources and fixture construction source follow, so reproduction does not depend on access to a private binary or unseen rule bytes. `generate.py` is newly written and only writes the stated benign fixtures; the final retained physical fixtures are what both clients actually consumed. It is not run between paired consumers.

<details><summary>client.rs</summary>

```rust
use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let a:Vec<String>=std::env::args().collect();
 let source=std::fs::read_to_string(&a[1])?;
 let rules=Engine.load(&source)?;
 println!("LOAD accepted bytes={}",source.len());
 let cases=std::fs::read_to_string(&a[2])?;
 for (i,line) in cases.lines().enumerate() {
  let (method,uri)=line.split_once('\t').ok_or("tsv")?;
  let req=Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"15321").with_server_addr(b"127.0.0.1").with_server_port(b"8080");
  let mut tx=rules.transaction(req);
  println!("INPUT {i} {method} {uri}");
  println!("RETURN {i} connection {:?}",tx.process_connection()?);
  let mut seen=0;
  for phase in ["headers","body"] {
   let result=if phase=="headers" {tx.process_request_headers()?} else {tx.process_request_body()?};
   println!("RETURN {i} {phase} {result:?}");
   for m in &tx.messages()[seen..] {
    println!("RAW {i} {phase} {m:?}");
    println!("OBS {i} {phase} {} {} {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));
   }
   seen=tx.messages().len();
  }
 }
 Ok(())
}
```
</details>

<details><summary>native.cpp</summary>

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
int main(int argc,char**argv) {
 if(argc!=3)return 2;
 std::ifstream f(argv[1],std::ios::binary),input(argv[2]); if(!f||!input)return 3;
 std::ostringstream s;s<<f.rdbuf();const auto bytes=s.str();
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 int loaded=rules.load(bytes.c_str(),argv[1]);
 std::cout<<"LOAD "<<loaded<<" bytes="<<bytes.size()<<" error="<<rules.getParserError()<<"\n";
 if(loaded<0)return 4;
 std::string line;int i=0;
 while(std::getline(input,line)) {
  auto tab=line.find('\t');if(tab==std::string::npos)return 5;
  auto method=line.substr(0,tab),uri=line.substr(tab+1);
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"INPUT "<<i<<" "<<method<<" "<<uri<<"\n";
  std::cout<<"RETURN "<<i<<" connection "<<tx.processConnection("127.0.0.1",15321,"127.0.0.1",8080)<<"\n";
  std::cout<<"RETURN "<<i<<" uri "<<tx.processURI(uri.c_str(),method.c_str(),"1.1")<<"\n";
  size_t seen=0;
  for(const auto phase:{"headers","body"}) {
   int result=std::string(phase)=="headers"?tx.processRequestHeaders():tx.processRequestBody();
   std::cout<<"RETURN "<<i<<" "<<phase<<" "<<result<<"\n";
   size_t n=0;
   for(auto &m:tx.m_rulesMessages) {
    if(n++<seen)continue;
    std::cout<<"RAW "<<i<<" "<<phase<<" "<<m.log()<<"\n";
    std::cout<<"OBS "<<i<<" "<<phase<<" "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" "<<m.m_data<<"\n";
   }
   seen=tx.m_rulesMessages.size();
  }
  ++i;
 }
}
```
</details>

<details><summary>generate.py</summary>

```python
from pathlib import Path
p=Path('/tmp/t2193/fixtures')
base='''SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:219300,phase:1,pass,log,msg:'method-get'"
SecRule REQUEST_URI "@beginsWith /orchard?" "id:219301,phase:1,pass,log,msg:'uri-control'"
SecAction "id:219302,phase:1,pass,nolog,setvar:TX.seen=seed,setvar:TX.simple=empty"
SecRule ARGS_GET:/^hamper_/ "@streq QUINCE" "id:219303,phase:1,pass,log,msg:'query-chain',chain"
SecRule REQUEST_METHOD "@streq GET" "setvar:TX.seen=%{MATCHED_VAR}"
SecRule TX:seen "@streq GET" "id:219304,phase:1,pass,log,msg:'next-gate',logdata:'%{TX.seen}'"
SecRule ARGS_GET:/^hamper_/ "@streq DAMSON" "id:219305,phase:1,pass,log,msg:'simple',setvar:TX.simple=%{MATCHED_VAR}"
SecRule TX:seen "@rx .+" "id:219306,phase:2,pass,log,msg:'later',logdata:'%{TX.seen}|%{TX.simple}'"
'''
(p/'new_pattern.conf').write_text(base)
(p/'new_literal.conf').write_text(base.replace('ARGS_GET:/^hamper_/','ARGS_GET:hamper_37'))
(p/'new_suffix.conf').write_text(base.replace('/^hamper_/','/_37$/'))
(p/'new_addition.conf').write_text(base.replace('SecRule ARGS_GET:/^hamper_/ "@streq QUINCE"','SecRule ARGS_GET:unplanted "@streq QUINCE"')+'SecRuleUpdateTargetById 219303 "ARGS_GET:/^hamper_/"\n')
(p/'new_addition_literal.conf').write_text(base.replace('SecRule ARGS_GET:/^hamper_/ "@streq QUINCE"','SecRule ARGS_GET:unplanted "@streq QUINCE"')+'SecRuleUpdateTargetById 219303 "ARGS_GET:hamper_37"\n')
queries=['hamper_37=QUINCE&hamper_82=DAMSON','hamper_37=FIG&hamper_82=DAMSON','other_37=QUINCE','hamper_37=QUINCE&hamper_37=DAMSON','hamper_37=DAMSON&hamper_37=QUINCE','hamper_37=QUINCE&hamper_82=DAMSON']
(p/'new.tsv').write_text(''.join('GET\t/orchard?'+q+'\n' for q in queries))
# Literal public rules from #1026 comment 7793216063, distinct from new tests.
public='''SecRuleEngine On
SecRule ARGS_GET:/^basket_/ "@streq MANGO" "id:211530,phase:1,pass,log,msg:'query-chain',chain"
SecRule REQUEST_METHOD "@streq NECTARINE" "setvar:TX.query_seen=%{MATCHED_VAR}"
SecRule TX:query_seen "@rx .+" "id:211531,phase:1,pass,log,msg:'query-immediate',logdata:'%{TX.0}|%{TX.1}|%{TX.2}|%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule TX:query_seen "@rx .+" "id:211532,phase:2,pass,log,msg:'query-later',logdata:'%{TX.0}|%{TX.1}|%{TX.2}|%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
'''
(p/'public_pattern.conf').write_text(public)
(p/'public_literal.conf').write_text(public.replace('ARGS_GET:/^basket_/','ARGS_GET:basket_02'))
(p/'public_miss.conf').write_text(public.replace('@streq MANGO','@streq LYCHEE'))
(p/'public.tsv').write_text(''.join(m+'\t/fruit?basket_02=MANGO&basket_11=PLUM\n' for m in ['NECTARINE','MANGO','NECTARINE']))
# One bounded observable candidate-effect control, no inference about traversal internals.
cand='''SecRuleEngine On
SecAction "id:219320,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.children=0,setvar:TX.labels=seed"
SecRule ARGS_GET:/^hamper_/ "@rx ^(QUINCE|DAMSON)$" "id:219321,phase:1,pass,log,capture,msg:'candidate',setvar:TX.hits=+1,setvar:TX.labels=%{TX.labels}-%{MATCHED_VAR},chain"
SecRule TX:hits "@eq 2" "setvar:TX.children=+1"
SecRule TX:labels "@rx .+" "id:219322,phase:2,pass,log,msg:'candidate-witness',logdata:'%{TX.hits}|%{TX.children}|%{TX.labels}|%{TX.1}'"
'''
(p/'candidate_pattern.conf').write_text(cand)
(p/'candidate_literal.conf').write_text(cand.replace('ARGS_GET:/^hamper_/','ARGS_GET:hamper_37'))
count='''SecRuleEngine On
SecRule &ARGS_GET:/^hamper_/ "@eq 2" "id:219330,phase:1,pass,log,msg:'count-two',logdata:'%{MATCHED_VAR}'"
SecRule &ARGS_GET:hamper_37 "@eq 2" "id:219331,phase:1,pass,log,msg:'literal-count-two',logdata:'%{MATCHED_VAR}'"
'''
(p/'count.conf').write_text(count)
# #938 ByMsg: ordinary non-chain rule, original pattern and added literal member.
target='''SecRuleEngine On
SecAction "id:219340,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=empty"
SecRule ARGS_GET:/^hamper_/ "@streq DAMSON" "id:219341,phase:1,pass,log,msg:'fruit-label',setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR}"
SecRule TX:saved "@rx .+" "id:219342,phase:2,pass,log,msg:'target-witness',logdata:'%{TX.hits}|%{TX.saved}'"
'''
(p/'target_noaddition.conf').write_text(target)
(p/'target_addition.conf').write_text(target+'SecRuleUpdateTargetByMsg "fruit-label" "ARGS_GET:extra"\n')
(p/'target_literaladdition.conf').write_text(target.replace('ARGS_GET:/^hamper_/','ARGS_GET:hamper_37')+'SecRuleUpdateTargetByMsg "fruit-label" "ARGS_GET:extra"\n')
(p/'target.tsv').write_text(''.join('GET\t/orchard?'+q+'\n' for q in ['hamper_37=DAMSON','extra=DAMSON','hamper_37=FIG&extra=FIG','hamper_37=DAMSON&extra=DAMSON','unrelated=DAMSON','extra=DAMSON']))
```
</details>

<details><summary>run.py</summary>

```python
from pathlib import Path
import subprocess,json,hashlib,difflib
root=Path('/tmp/t2193'); out=root/'raw';out.mkdir(exist_ok=True)
rows=[]
for fixture in sorted((root/'fixtures').glob('*.conf')):
 inputs=root/'fixtures'/('public.tsv' if fixture.name.startswith('public') else 'target.tsv' if fixture.name.startswith('target') else 'new.tsv')
 before=[hashlib.sha256(p.read_bytes()).hexdigest() for p in [fixture,inputs]]
 streams={};returns={}
 for engine in ['rust','native']:
  cmd=['cargo','run','--locked','-p','modsec','--example','t2193_pair','--'] if engine=='rust' else [str(root/'native')]
  cmd += [str(fixture),str(inputs)]
  result=subprocess.run(cmd,capture_output=True,text=True)
  (out/(fixture.stem+'.'+engine+'.stdout')).write_text(result.stdout)
  (out/(fixture.stem+'.'+engine+'.stderr')).write_text(result.stderr)
  obs=[x for x in result.stdout.splitlines() if x.startswith('OBS ')]
  (out/(fixture.stem+'.'+engine+'.obs')).write_text('\n'.join(obs)+'\n')
  streams[engine]=obs; returns[engine]=result.returncode
  with (root/'commands.jsonl').open('a') as f: f.write(json.dumps({'argv':cmd,'cwd':'/workspace','exit':result.returncode})+'\n')
 after=[hashlib.sha256(p.read_bytes()).hexdigest() for p in [fixture,inputs]]
 assert before==after
 diff=list(difflib.unified_diff(streams['native'],streams['rust'],fromfile='native',tofile='rust',lineterm=''))
 (out/(fixture.stem+'.diff')).write_text('\n'.join(diff)+'\n')
 rows.append({'fixture':fixture.name,'input':inputs.name,'hashes':before,'same_physical_paths':True,'native_rows':len(streams['native']),'rust_rows':len(streams['rust']),'equal':streams['native']==streams['rust'],'exit':returns})
(root/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
for r in rows: print(r['fixture'],r['native_rows'],r['rust_rows'],r['equal'],r['exit'])
```
</details>

Complete local durable source-evidence artifact: `b9719d89-8634-40c7-b0bd-dac8db05216f`, SHA-256 `80934091c5b8a349fd87d383c17a925f51fe32d48a1faae7c198a40d7a29c8f1` (report, both source/raw directories, origin comments, manifest, final 56/56 repeat comparison). Public report artifact `34a74773-b884-49f1-bade-3cc7134b2aec`. All executable sources and fixture construction are inline above; no private executable is required.


<!-- kon-swarm:0f796a6a8466dfed89db1bc334ab47e4c68ae3c072cbc636635e21080ed2c623 -->