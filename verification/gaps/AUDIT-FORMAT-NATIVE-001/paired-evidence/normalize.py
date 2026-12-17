from pathlib import Path
import json,re,sys
p=Path('/tmp/t2125-evidence');stage=sys.argv[1];out=p/stage
rows=[]
def normalize(data):
 text=data.decode('utf-8')
 text=re.sub(r'---[A-Za-z0-9]+---([AZ])--',r'---BOUNDARY---\1--',text)
 text=re.sub(r'\[\d\d/[A-Za-z]{3}/\d{4}:\d\d:\d\d:\d\d [+-]\d{4}\]', '[TIMESTAMP OFFSET]',text)
 return text
def phases(text,rust):
 result=[];tx=None
 for line in text.splitlines():
  if line.startswith('tx='):tx=line.split()[0][3:]
  elif ' messages=' in line:
   prefix,msg=line.split(' messages=',1)
   label,ret=prefix.split(' return=',1)
   ids=re.findall(r'rule_id: RuleId\((\d+)\)',msg) if rust else re.findall(r'(\d+):[^,]*,',msg)
   if rust and not ids:ids=re.findall(r'rule_id: (\d+)',msg)
   result.append(dict(tx=tx,phase=label,result=ret,rule_ids=ids))
 return result
for d in sorted(out.iterdir()):
 if not d.is_dir():continue
 native=(d/'native.stdout').read_text();rust=(d/'rust.stdout').read_text()
 accepted_n=bool(re.search(r'^load=\d+',native,re.M));accepted_r='load=accepted' in rust
 physical=(d/'native.physical').read_text()
 nrecords=re.findall(r'---[^\n]+---A--\n.*?---[^\n]+---Z--\n\n',physical,re.S)
 jsonrecords=[json.loads(line) for line in physical.splitlines() if line.startswith('{')]
 normalized_n=[normalize(x.encode()) for x in nrecords];normalized_r=[normalize(f.read_bytes()) for f in sorted(d.glob('*.serial'))]
 pn=phases(native,False);pr=phases(rust,True)
 messages_n=[(x['tx'],x['phase'],x['rule_ids']) for x in pn if x['phase']!='uri']
 messages_r=[(x['tx'],x['phase'],x['rule_ids']) for x in pr]
 item=dict(case=d.name,native_accept=accepted_n,rust_accept=accepted_r,native_records=len(nrecords)+len(jsonrecords),native_format='JSON' if jsonrecords else 'Native' if nrecords else 'none',rust_records=len(normalized_r),normalized_physical_equal=normalized_n==normalized_r if accepted_n and accepted_r and not jsonrecords else None,message_id_order_equal=messages_n==messages_r if accepted_n and accepted_r else None,native_normalized=normalized_n,rust_normalized=normalized_r,native_phases=pn,rust_phases=pr)
 (d/'normalized.json').write_text(json.dumps(item,indent=2)+'\n');rows.append(item)
(out/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
for r in rows:print(r['case'],r['native_accept'],r['rust_accept'],r['native_records'],r['native_format'],r['rust_records'],r['normalized_physical_equal'],r['message_id_order_equal'])
