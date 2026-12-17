from pathlib import Path
import json
p=Path(__file__).parent
def parse(name):
 rows={}; case=None; key=None
 lines=(p/name).read_text().splitlines()
 assert lines[0]=='LOAD\tOK',(name,lines[:1])
 for line in lines[1:]:
  x=line.split('\t')
  if x[0]=='CASE':case=x[1]
  elif x[0]=='SNAP':key=(case,x[1]);assert key not in rows;rows[key]=[]
  elif x[0]=='MSG':assert len(x)==4;rows[key].append(x[1:])
  else:raise ValueError(line)
 assert len(rows)==36,(name,len(rows))
 return rows
a=parse('cpp.raw');b=parse('rust.raw')
assert a.keys()==b.keys()
diffs=[{'case':k[0],'stage':k[1],'cpp':a[k],'rust':b[k]} for k in a if a[k]!=b[k]]
assert parse('cpp.repeat.raw')==a
assert parse('rust.repeat.raw')==b
(p/'comparison.json').write_text(json.dumps({'snapshots':len(a),'equal':len(a)-len(diffs),'differences':diffs,'cpp_repeat_equal':True,'rust_repeat_equal':True},indent=2)+'\n')
# Show only phase-3 override rules at response, excluding retained phase-1 rows.
lines=['case\toverride-upper value/count\toverride-lower value/count']
for k,ms in a.items():
 if k[1]!='response':continue
 out=[]
 for label in ['override-upper','override-lower']:
  out.append(';'.join(m[1].removeprefix(label+':').removesuffix(':phase3') for m in ms if m[1].startswith(label+':') and m[1].endswith(':phase3')))
 lines.append(k[0]+'\t'+'\t'.join(out))
(p/'override-matrix.tsv').write_text('\n'.join(lines)+'\n')
print(json.dumps({'snapshots':len(a),'equal':len(a)-len(diffs),'differences':len(diffs),'repeats_equal':True}))
assert not diffs
