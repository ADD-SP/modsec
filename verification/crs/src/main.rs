#![forbid(unsafe_code)]
//! Offline adapter for the official OWASP CRS regression fixtures.
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

fn fixtures(root: &Path) -> io::Result<Vec<PathBuf>> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(d)? {
            let p = entry?.path();
            if p.is_dir() {
                walk(&p, out)?
            } else if matches!(p.extension().and_then(|s| s.to_str()), Some("yaml" | "yml")) {
                out.push(p)
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, &mut out)?;
    out.sort();
    Ok(out)
}
fn run() -> io::Result<()> {
    let root = env::args()
        .nth(1)
        .unwrap_or_else(|| "/opt/owasp-crs-4.31.0/tests/regression/tests".into());
    let paths = fixtures(Path::new(&root))?;
    let adapter = r#"import json,sys,yaml
root=sys.argv[1]
actuals={}
if len(sys.argv)>2 and sys.argv[2] != '-':
 with open(sys.argv[2],encoding='utf-8') as f: actuals=json.load(f)
def b(x): return str(x if x is not None else '').encode('utf-8')
def hx(x):
 z=b(x); return z.hex() if z else '-'
def pairs(x):
 if not isinstance(x,dict): return []
 return [(str(k),str(v)) for k,v in x.items()]
for idx,path in enumerate(sys.argv[3:] if len(sys.argv)>2 else sys.argv[2:]):
 try:
  with open(path,encoding='utf-8') as f: doc=yaml.safe_load(f)
 except Exception as e:
  print(json.dumps({'index':idx,'path':path,'assessment':'unassessable: YAML parse failed','error':str(e)})); continue
 if not isinstance(doc,dict): doc={}
 for test in doc.get('tests',[]) or []:
  stages=test.get('stages',[]) or []; cases=[]; stage_meta=[]; issue=None
  for stage in stages:
   inp=stage.get('input',{}) or {}; out=stage.get('output',{}) or {}; response=out.get('response',{}) or {}
   headers=pairs(inp.get('headers')); rh=pairs(response.get('headers'))
   tx=['-','0',hx(inp.get('dest_addr','127.0.0.1')),str(inp.get('port',80)),hx(inp.get('method','GET')),hx(inp.get('uri','/')),hx(str(inp.get('version','HTTP/1.1')).removeprefix('HTTP/')),str(len(headers))]
   for k,v in headers: tx += [hx(k),hx(v)]
   tx += [hx(inp.get('data','')),str(response.get('status',200)),hx(response.get('protocol','HTTP/1.1')),str(len(rh))]
   for k,v in rh: tx += [hx(k),hx(v)]
   tx += [hx(response.get('body',''))]
   cases.append(tx); stage_meta.append({'input':inp,'output':out})
  ids=[]
  for s in stages:
   ids += list((((s.get('output') or {}).get('log') or {}).get('expect_ids') or []))
  key=path+'#'+str(test.get('test_id'))
  actual=actuals.get(key)
  assertions=[]
  for i,s in enumerate(stages):
   expected=(s.get('output') or {}).get('log') or {}
   observed=(actual[i] if actual is not None and i<len(actual) else None)
   if observed is None: result='unassessable: actual stage result not supplied'
   else:
    found=set(observed.get('ids',[])); yes=set(expected.get('expect_ids',[]) or []); no=set(expected.get('no_expect_ids',[]) or [])
    if set(expected)-{'expect_ids','no_expect_ids'}: result='unassessable: assertion includes fields other than rule IDs'
    elif not isinstance(observed,dict) or not isinstance(observed.get('ids'),list): result='unassessable: actual stage lacks an ids array'
    elif len(actual) != len(stages): result='unassessable: actual stage count does not match fixture'
    else: result={'assertion_passed': bool(yes <= found and not (no & found)), 'assertion_kind':'rule-id membership only'}
   assertions.append({'stage':i,'result':result,'expected':expected,'actual':observed})
  meta={'path':path,'test_id':test.get('test_id'),'desc':test.get('desc'),'rule_id':doc.get('rule_id'),'expected_ids':ids,'stages':stage_meta,'expectation': [s.get('output',{}) for s in stages], 'assertion_results':assertions,'actual_join_key':key,'rules_fixture':None,'configuration_fixture':{'base':'tests/regression/config.ini','overrides':'tests/regression/tests/config.yaml and applicable suite-specific files; unresolved by adapter'},'response_fixture_semantics':'response fields are serialized from each stage output.response; omitted fields use explicit documented defaults'}
  if not cases: issue='no transaction stage; rejection-only classification not established'
  # CRS configuration is retained separately as source fixture; rule payload requires caller configuration.
  meta['assessment']='unassessable: fixture expectations recorded; rules/config not yet joined and no engine actuals'
  wire=['v1','-',str(len(cases))]
  for c in cases: wire += c
  print(json.dumps({'case_v1':'\t'.join(wire) if cases else None,'metadata':meta,'assessment':issue or meta['assessment']},ensure_ascii=False,separators=(',',':')))
"#;
    let mut cmd = Command::new("python3");
    cmd.args(["-c", adapter, &root]);
    let actuals = env::var("CRS_ACTUALS_JSON").unwrap_or_else(|_| "-".into());
    cmd.arg(actuals);
    for p in &paths {
        cmd.arg(p);
    }
    let parsed = cmd.output()?;
    if !parsed.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&parsed.stderr).to_string(),
        ));
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    out.write_all(&parsed.stdout)?;
    out.flush()
}
fn main() {
    if let Err(e) = run() {
        eprintln!("fixture adapter failed: {e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventories_sorted_yaml_files() {
        let d = env::temp_dir().join(format!("crs-fixtures-{}", std::process::id()));
        fs::create_dir_all(d.join("b")).unwrap();
        fs::write(d.join("b/x.yml"), b"").unwrap();
        fs::write(d.join("a.yaml"), b"").unwrap();
        fs::write(d.join("skip.txt"), b"").unwrap();
        let f = fixtures(&d).unwrap();
        assert_eq!(f.len(), 2);
        assert!(f[0] < f[1]);
        fs::remove_dir_all(d).unwrap();
    }
}
