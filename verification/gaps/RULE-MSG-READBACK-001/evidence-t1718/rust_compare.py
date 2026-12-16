from pathlib import Path
import json,re,collections
b=Path(__file__).resolve().parent
native={s['file']:s for s in json.loads((b/'normalized.json').read_text())}
def event(line):
 _,id,phase,data=line.split(' ',3);msg,data=data.split('|')
 return dict(id=int(id),phase=int(phase),msg=bytes.fromhex(msg).decode(),data=bytes.fromhex(data).decode())
def parse(path):
 text=path.read_text();lines=text.splitlines();load=next(x for x in lines if x.startswith('LOAD '))
 out=dict(load=load,accepted=int(load.split()[1])>=0,transactions=[])
 for block in text.split('BEGIN ')[1:]:
  lines=block.splitlines();tx=dict(order=int(lines[0].split()[0]),method=lines[0].split()[1],returns={},attachments={},host=[],snapshots={});stage=None
  for l in lines[1:]:
   if l.startswith('HOSTR '):tx['host'].append(event(l))
   elif l.startswith('RETURN '):_,k,v=l.split(' ',2);tx['returns'][k]=v
   elif l.startswith('ATTACH '):_,k,v=l.split(' ',2);tx['attachments'][k]=v
   elif l.startswith('SNAP '):stage=l[5:];tx['snapshots'][stage]=dict(events=[],tx={})
   elif l.startswith('EVENT '):tx['snapshots'][stage]['events'].append(event(l))
   elif l.startswith('TX '):_,k,p,v=l.split(' ',3);tx['snapshots'][stage]['tx'][k]=None if p=='missing' else bytes.fromhex(v).decode()
  out['transactions'].append(tx)
 return out
all_results={};summary=[]
for rev in ['before','after']:
 results=[]
 for name,n in native.items():
  p=b/('rust-raw-'+rev)/(name+'.stdout');r=parse(p)
  assert p.read_text().splitlines()[0]=='CONFIG '+(b/'fixtures'/name).read_bytes().hex()
  assert r['accepted']==bool(n['transactions']),name
  issues=[]
  for nt,rt in zip(n['transactions'],r['transactions']):
   assert (nt['order'],nt['method'])==(rt['order'],rt['method'])
   for stage in ['request_headers','logging']:
    if nt['snapshots'][stage]!=rt['snapshots'][stage]:issues.append(dict(tx=rt['order'],field=stage,native=nt['snapshots'][stage],rust=rt['snapshots'][stage]))
   # Native host callback contains formatted text; retain raw, compare IDs plus
   # full message/data semantics from native corresponding retained records.
   ne=nt['snapshots']['logging']['events'];assert [h['id'] for h in nt['host']]==[e['id'] for e in ne]
   if ne!=rt['host']:issues.append(dict(tx=rt['order'],field='host',native=ne,rust=rt['host']))
   for k,v in rt['returns'].items():
    if v!=('construction' if k=='uri' else 'Ok(Continue)'):issues.append(dict(tx=rt['order'],field='return '+k,rust=v,native=nt['returns'].get(k)))
   if any(v!='Ok(())' for v in rt['attachments'].values()):issues.append(dict(tx=rt['order'],field='attachment',rust=rt['attachments']))
  results.append(dict(file=name,**r,issues=issues))
  summary.append(dict(revision=rev,file=name,accepted=r['accepted'],transactions=len(r['transactions']),issues=len(issues),fields=sorted(set(i['field'] for i in issues))))
 (b/('rust-normalized-'+rev+'.json')).write_text(json.dumps(results,indent=2)+'\n');all_results[rev]=results
 print(rev,'accepted',sum(x['accepted'] for x in results),'tx',sum(len(x['transactions']) for x in results),'matching accepted',sum(x['accepted'] and not x['issues'] for x in results),'differing files',sum(bool(x['issues']) for x in results))
(b/'rust-comparison-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
with (b/'rust-comparison.tsv').open('w') as f:
 f.write('file\tbefore_issue_count\tafter_issue_count\n')
 for x,y in zip(all_results['before'],all_results['after']):f.write(f"{x['file']}\t{len(x['issues'])}\t{len(y['issues'])}\n")
