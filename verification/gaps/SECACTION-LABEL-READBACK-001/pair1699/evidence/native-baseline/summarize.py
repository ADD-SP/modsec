from pathlib import Path
import re
root=Path(__file__).resolve().parent
rows=['case\tstatus\tfirst_call_target\tfirst_call_effect\tfirst_call_meta\tfirst_call_sourceid\tfirst_call_label']
accepted=rejected=calls=0
for case,status in (line.split('\t') for line in (root/'statuses.tsv').read_text().splitlines()):
 text=(root/'raw'/f'{case}.txt').read_text()
 if status=='3':
  assert 'literalempty' in case and 'LOAD -1' in text
  rejected+=1;rows.append(f'{case}\trejected\t-\t-\t-\t-\t-');continue
 assert status=='0' and 'LOAD 3 error=""' in text,case
 lifecycle=case.startswith('lifecycle-')
 state,name,kind,update=case.removeprefix('lifecycle-').split('-')
 value='apple' if state=='apple' else ''
 declared={'bare':value,'prefix':'pear-'+value,'suffix':value+'-pear','repeat':value*2,'mixed':value}[name]
 assert text.count('FRESH retained=0')==2
 assert len(re.findall(r'^FRESHVAR .* absent $',text,re.M))==12
 chunks=re.split(r'CALL [01] BEGIN\n',text)[1:]
 assert len(chunks)==4
 for index,chunk in enumerate(chunks):
  matched=kind!='miss' and not(lifecycle and index>=2)
  retained=matched and (kind=='match' or bool(declared))
  callbacks=re.findall(r'^CALLBACK id=(\d+) msg=(.*?) data=(.*)$',chunk,re.M)
  ids=[int(x[0]) for x in callbacks]
  assert ids==([94000,94001,94002] if retained else [94000,94002]),(case,index,ids)
  if retained:assert callbacks[1][1]=='"'+declared+'"',(case,callbacks)
  expected={'label':('absent ' if state=='absent' else 'present "'+value+'"'),
   'effect':('present "plum"' if matched else 'absent '),
   'meta':('present "'+(declared if kind=='match' else '')+'"' if matched else 'absent '),
   'sourceid':('present "'+('94001' if kind=='match' else '')+'"' if matched else 'absent '),
   'order':'present "peach'+('-plum' if matched else '')+'"'}
  for key,val in expected.items():assert f'TXVAR {key} {val}\n' in chunk,(case,index,key,val)
  assert 'RETURN 1\n' in chunk
  records=re.findall(r'^RETAINED \d+ id=(\d+) msg=(.*?) data=(.*)$',chunk,re.M)
  multiplier=1 if index%2==0 else 2
  assert [int(x[0]) for x in records]==ids*multiplier,(case,index)
  assert records[-len(callbacks):]==callbacks,(case,index,'callback retained mismatch')
  calls+=1
 first=chunks[0]
 fields=[re.search(r'^TXVAR '+k+r' (.*)$',first,re.M)[1] for k in ['effect','meta','sourceid','label']]
 target=re.search(r'^CALLBACK id=94001 (.*)$',first,re.M)
 rows.append('\t'.join([case,'accepted',target[1] if target else 'omitted']+fields))
 accepted+=1
(root/'summary.tsv').write_text('\n'.join(rows)+'\n')
print(f'{accepted} accepted configs; {rejected} rejected controls; {calls} successful calls asserted; all callbacks agree with ordered retained records')
