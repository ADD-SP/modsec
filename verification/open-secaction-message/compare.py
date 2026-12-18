from pathlib import Path
import re,json,sys

def parse(path,native):
 lines=path.read_text().splitlines(); load=int(re.search(r'^load=(-?\d+)',path.read_text(),re.M)[1])
 obj={'load':load,'transactions':[]}
 if load<0:return obj
 for l in lines:
  if l.startswith('tx='):
   m=re.fullmatch(r'tx=(\d+) method=(\w+)',l); tx={'index':int(m[1]),'method':m[2],'stages':[]};obj['transactions'].append(tx)
  elif l.startswith('stage='):
   stage={'phase':int(l[6:]),'messages':[]};tx['stages'].append(stage)
  elif l.startswith('uri-result='):assert l=='uri-result=1'
  elif l.startswith('result='):
   if native:
    m=re.fullmatch(r'result=(\d+) intervention=(\d+) status=(\d+) fruit=(.*)',l);assert m
    assert m[1]=='1';stage.update(outcome='deny' if m[2]=='1' else 'continue',status=int(m[3]) if m[2]=='1' else None,fruit=None if m[4]=='<absent>' else m[4])
   else:
    m=re.fullmatch(r'result=Ok\((.*?)\) fruit=(.*)',l);assert m,l
    hit=m[1]!='Continue';status=int(re.search(r'status: (\d+)',m[1])[1]) if hit else None
    stage.update(outcome='deny' if hit else 'continue',status=status,fruit=json.loads(m[2][5:-1]) if m[2].startswith('Some(') else None)
  elif native and l.startswith('retained='):
   fields=dict(re.findall(r'\[(\w+) "(.*?)"\]',l)); fields={k:re.sub(r'\\x([0-9a-fA-F]{2})',lambda m:chr(int(m[1],16)),v) for k,v in fields.items()};msg={k:fields[k] for k in ['id','msg','data','rev','ver','severity','accuracy','maturity']};stage['messages'].append(msg)
  elif not native and l.startswith('log='):
   def opt(k):
    m=re.search(r'\b'+k+r': (None|Some\((.*?)(?:\)),)',l)
    assert m,(k,l)
    return '' if m[1]=='None' else m[2]
   vals={k:opt(k) for k in ['message','logdata','revision','version','severity','accuracy','maturity']}
   def txt(x):return json.loads(x) if x else ''
   msg={'id':re.search(r'rule_id: (\d+)',l)[1],'msg':txt(vals['message']),'data':txt(vals['logdata']),'rev':txt(vals['revision']),'ver':txt(vals['version']),'severity':vals['severity'] or '0','accuracy':vals['accuracy'] or '0','maturity':vals['maturity'] or '0'};stage['messages'].append(msg)
 return obj
def compare(root):
 rows=[]
 for p in sorted((root/'inputs').glob('*.conf')):
  n=parse(root/'native'/(p.stem+'.stdout'),True);r=parse(root/'rust'/(p.stem+'.stdout'),False)
  for result in [n,r]:
   if result['load'] >= 0:
    assert [(t['index'],t['method']) for t in result['transactions']] == [(1,'HEAD'),(2,'GET'),(3,'HEAD')], p
    for t in result['transactions']:
     stages=t['stages']
     assert [s['phase'] for s in stages] == list(range(1,len(stages)+1)), p
     assert all('outcome' in s for s in stages), p
     assert stages[-1]['phase']==5 or stages[-1]['outcome']=='deny', p
  rows.append({'case':p.name,'compatible':n==r,'native':n,'rust':r})
 (root/'normalized.json').write_text(json.dumps(rows,indent=2))
 for x in rows: print(x['case'],'AGREE' if x['compatible'] else 'DIFFER',x['native']['load'],x['rust']['load'])
 print('TOTAL',len(rows),'AGREE',sum(x['compatible'] for x in rows),'DIFFER',sum(not x['compatible'] for x in rows))
 return rows

if __name__ == '__main__':
 compare(Path(sys.argv[1]))
