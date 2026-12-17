import pathlib,json,ast
p=pathlib.Path(__file__).parent
out={}
for side in ['native','rust-before','rust-after']:
 rows=[]
 for line in (p/'raw'/f'{side}.txt').read_text().splitlines():
  cells=line.split('\t'); row={'kind':cells[0],'case_or_file':cells[1]}
  if cells[0]=='LOAD':row['accepted']=cells[2]=='accepted';row['detail']=cells[3:]
  else:
   for cell in cells[2:]:
    k,v=cell.split('=',1)
    if side!='native' and k in ['data','tags']:
     if k=='data':v=bytes(ast.literal_eval(v[5:-1])).decode() if v.startswith('Some(') else None
     else:v=[bytes(x).decode() for x in ast.literal_eval(v[5:-1])]
    elif side!='native' and k=='msg':v=ast.literal_eval(v[5:-1]) if v.startswith('Some(') else None
    elif side=='native' and k=='tags':v=v.split(',') if v else []
    row[k]=v
  rows.append(row)
 out[side]=rows
(p/'normalized.json').write_text(json.dumps(out,indent=2)+'\n')
def messages(side):
 return {r['case_or_file']:[{k:t[k] for k in ['id','msg','data','tags']} for t in out[side] if t['kind']=='MESSAGE' and t['case_or_file']==r['case_or_file']] for r in out[side] if r['kind']=='CASE'}
a,b=messages('native'),messages('rust-after')
comparison={k:{'equal':v==b.get(k),'native':v,'rust-after':b.get(k)} for k,v in a.items()}
(p/'comparison.json').write_text(json.dumps(comparison,indent=2)+'\n')
for k,v in comparison.items(): print(k, 'equal' if v['equal'] else ('Rust not executed' if v['rust-after'] is None else 'DIFFERENT'))
