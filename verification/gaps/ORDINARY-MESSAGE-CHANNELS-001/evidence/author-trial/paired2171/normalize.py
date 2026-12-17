from pathlib import Path
import json,re
p=Path('/tmp/paired2171')
modes=['RelevantOnly','On','Off','original-pear','Matrix-RelevantOnly','Matrix-On','Matrix-Off']
def records(path):
 d={};server={}
 for line in path.read_text().splitlines():
  f=line.split('\t'); tag=f[0]
  if tag not in ['SERVER','RETAINED','MESSAGES','VIEW','TX','SELECTED','HOST-H']:continue
  key=(f[1],f[2]);v=d.setdefault(key,{'messages':[],'tx':{},'host_h':[]})
  if tag in ['RETAINED','MESSAGES']:v['messages'].append({'id':int(f[3]),'msg':f[4],'data':f[5]})
  elif tag=='SERVER':server.setdefault(key,[]).append({'id':int(f[3]),'msg':f[4],'data':f[5]})
  elif tag=='TX':v['tx'][f[3]]=f[4]
  elif tag=='SELECTED':v['decision']=f[3];v['selected']=f[4]=='true'
  elif tag=='HOST-H':v['host_h'].append(int(f[3]))
 return d,server
out=[];table=[]
for mode in modes:
 n,callbacks=records(p/f'native-{mode}.out');r,_=records(p/f'before-{mode}.out')
 previous=b'';emits={}
 for id,stage in n:
  if not stage.startswith('p5-'):continue
  call=stage[-1];blob=(p/f'native-{mode}-{id}-{call}.audit').read_bytes()
  assert blob.startswith(previous),(mode,id,stage)
  new=blob[len(previous):];previous=blob
  emits[(id,stage)]={'present':bool(new),'ids':[int(x) for x in re.findall(rb'\[id "(\d+)"\]',new)],'raw_bytes':len(new)}
 for key in n:
  native=n[key];rust=r[key];id,stage=key
  # Callback is incremental; reconstruct cumulative observable messages without merging transaction IDs.
  stages=['p1','p5-1','p5-2','p5-3'];cum=[]
  for st in stages[:stages.index(stage)+1]:cum+=callbacks.get((id,st),[])
  row={'mode':mode,'id':id,'stage':stage,'native':native,'native_callback_increment':callbacks.get(key,[]),'native_callback_cumulative':cum,'rust':rust,'native_emission':emits.get(key),'retained_equal_messages':native['messages']==rust['messages'],'callback_equal_retained':cum==native['messages'],'tx_equal':native['tx']==rust['tx']}
  if key in emits:row['selection_equal_emission']=rust['selected']==emits[key]['present'];row['host_h_equal_emitted_ids']=rust['host_h']==emits[key]['ids'] if emits[key]['present'] else rust['host_h']==[]
  out.append(row)
  if stage=='p5-3':table.append([mode,id,','.join(str(m['id']) for m in native['messages']),','.join(str(m['id']) for m in rust['messages']),rust['decision'],emits[key]['present']])
(p/'normalized-before.json').write_text(json.dumps(out,indent=2)+'\n')
(p/'summary-before.tsv').write_text('mode\tid\tnative_retained_and_callback_ids\trust_messages_ids\trust_audit_decision\tnative_emission\n'+'\n'.join('\t'.join(map(str,r)) for r in table)+'\n')
print('paired host snapshots',len(out),'retained mismatches',sum(not r['retained_equal_messages'] for r in out),'callback != retained',sum(not r['callback_equal_retained'] for r in out),'TX mismatches',sum(not r['tx_equal'] for r in out),'selection mismatches',sum(not r.get('selection_equal_emission',True) for r in out),'host H mismatches',sum(not r.get('host_h_equal_emitted_ids',True) for r in out))
for row in table:
 if row[0]=='Matrix-RelevantOnly':print('\t'.join(map(str,row)))
