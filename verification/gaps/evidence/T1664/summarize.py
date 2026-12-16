from pathlib import Path
import json
root=Path(__file__).parent
out={}
for f in sorted((root/'fixtures').glob('*.conf')):
 row={}
 for mode in ['native','pre','post']:
  text=(root/'raw'/mode/(f.stem+'.out')).read_text()
  load='reject' if 'load=-1' in text or 'load=error' in text else 'accept'
  tx=[];current=None
  for line in text.splitlines():
   if line.startswith('tx='):
    current={'outcome':line.split('headers=')[1],'messages':[]};tx.append(current)
   if line.startswith('message='):
    a,b,c=line[8:].split('|'); current['messages'].append([int(a),bytes.fromhex(b).decode(),bytes.fromhex(c).decode()])
  row[mode]={'load':load,'transactions':tx}
 out[f.stem]=row
(root/'normalized.json').write_text(json.dumps(out,indent=2)+'\n')
with (root/'summary.tsv').open('w') as fp:
 fp.write('case\tnative\tpre\tpost\n')
 for name,row in out.items():
  fields=[]
  for mode in ['native','pre','post']:
   a=row[mode]
   if a['load']=='reject':fields.append('LOAD REJECT');continue
   t=a['transactions'][1]; fields.append(t['outcome']+' '+repr(t['messages']))
  fp.write(name+'\t'+'\t'.join(fields)+'\n')
def semantics(a):
 return {'load':a['load'],'transactions':[{'outcome':'Continue' if t['outcome'] in ('1','Ok(Continue)') else t['outcome'],'messages':t['messages']} for t in a['transactions']]}
comparison={name:{'native_pre_equal':semantics(row['native'])==semantics(row['pre']),'native_post_equal':semantics(row['native'])==semantics(row['post'])} for name,row in out.items()}
(root/'comparison.json').write_text(json.dumps(comparison,indent=2)+'\n')
print('fixtures',len(out),'native/pre equal',sum(r['native_pre_equal'] for r in comparison.values()),'native/post equal',sum(r['native_post_equal'] for r in comparison.values()))
