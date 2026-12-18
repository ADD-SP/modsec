import os,sys,json,subprocess,tempfile,shutil,hashlib,re
from pathlib import Path
OUT=Path(sys.argv[1]); OUT.mkdir(exist_ok=True)
sys.path.insert(0,'/workspace/verification/audit-json-sections')
from compare import normalized,controls
controls()
env=dict(os.environ,TZ=':UTC',LC_ALL='C',CARGO_NET_OFFLINE='true')
summary=[]
for kind in ['Serial','Concurrent']:
 for parts in ['default','ABIJDEFHZ','ABCFHZ']:
  for initial in ['Off','On','RelevantOnly']:
   for missing in ['none','connection','response']:
    name=f'{kind}-{parts}-{initial}-{missing}'; dest=OUT/name;dest.mkdir(exist_ok=True)
    root=Path(tempfile.mkdtemp(prefix='willow-paired-')); seen={}; ids={}
    config=f'''SecRuleEngine On
SecAuditEngine {initial}
SecAuditLogType {kind}
SecAuditLogFormat JSON
SecAuditLog {root}/audit.log
SecAuditLogStorageDir {root}/records
SecAuditLogRelevantStatus "^429$"
SecRequestBodyAccess On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecRule REQUEST_URI "@streq /allow-log" "id:79531,phase:1,pass,nolog,ctl:auditEngine=on"
SecRule REQUEST_URI "@streq /stop-log" "id:79532,phase:1,pass,nolog,ctl:auditEngine=off"
SecRule REQUEST_URI "@streq /status-log" "id:79533,phase:1,pass,nolog,ctl:auditEngine=relevantonly"
'''
    if parts!='default':config+=f'SecAuditLogParts {parts}\n'
    (dest/'complete.conf').write_text(config)
    for side,exe in [('native','/tmp/t2916-native'),('rust','/workspace/target/debug/examples/audit_missing_facts')]:
     shutil.rmtree(root);root.mkdir(mode=0o700);conf=root/'willow.conf';conf.write_text(config)
     p=subprocess.run([exe,str(conf),str(root),missing],capture_output=True,env=env)
     (dest/f'{side}.stdout').write_bytes(p.stdout);(dest/f'{side}.stderr').write_bytes(p.stderr)
     assert p.returncode==0,(name,side,p.stderr)
     saved=dest/side; shutil.copytree(root,saved,dirs_exist_ok=True)
     rows=[]
     if (root/'audit.log').exists():
      if kind=='Serial':rows=(root/'audit.log').read_bytes().splitlines()
      else:
       for row in (root/'audit.log').read_text().splitlines():
        path,offset,length,digest=row.split()[-4:];data=Path(path).read_bytes()
        assert offset=='0' and len(data)==int(float(length)) and digest=='md5:'+hashlib.md5(data).hexdigest(),row
        rows.append(data)
     (dest/f'{side}.records').write_bytes(b'\n'.join(rows)+ (b'\n' if rows else b''))
     seen[side]=[normalized(row) for row in rows]
     (dest/f'{side}.normalized.json').write_text(json.dumps(seen[side],indent=2))
     ids[side]=[json.loads(row)['transaction']['unique_id'] for row in rows]
    expected=['willow-0','willow-3'] if initial=='Off' else ['willow-0','willow-1','willow-3','willow-4']
    # RelevantOnly base selects 429 transactions, not quiet status 200.
    if initial=='RelevantOnly':expected=['willow-0','willow-3','willow-4']
    receipt={'case':name,'ids':ids,'expected_complete_ids':expected,'records_equal':seen['native']==seen['rust']}
    summary.append(receipt)
    if '--require-equal' in sys.argv:
     assert ids['native']==expected and ids['rust']==expected,receipt
     assert receipt['records_equal'],receipt
    if missing=='none':
     assert ids['native']==expected and ids['rust']==expected,receipt
     assert receipt['records_equal'],receipt
    shutil.rmtree(root)
(OUT/'summary.json').write_text(json.dumps(summary,indent=2))
print('groups',len(summary),'equal',sum(r['records_equal'] for r in summary))
