import pathlib,json
p=pathlib.Path('/tmp/t2089-before')
def parse(name):
 out={};key=None
 for line in (p/(name+'.raw')).read_text().splitlines():
  f=line.split('\t')
  if f[0]=='FILE': key=pathlib.Path(f[1]).stem;out[key]=[]
  if f[0] in ('LOAD','TX','COUNT','MSG','TAG'):out[key].append(line)
 return out
native=parse('native');rust=parse('rust')
for name,data in [('native',native),('rust',rust)]: (p/(name+'.projection.json')).write_text(json.dumps(data,indent=2)+'\n')
rows=[]
for key,n in native.items():
 r=rust[key];nl=n[0].split('\t')[1];rl=r[0].split('\t')[1]
 tags=[x.split('\t')[-1] for x in n if x.startswith('TAG\t1\t')][:8]
 rows.append({'case':key,'native':nl,'rust':rl,'projection_equal':n==r,'native_request_header_tags':tags})
(p/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
for x in rows:print(x['case'],x['native'],x['rust'],x['projection_equal'],','.join(x['native_request_header_tags']))
print('TOTAL',len(rows),'equal',sum(x['projection_equal'] for x in rows),'native accept',sum(x['native']=='OK' for x in rows),'rust accept',sum(x['rust']=='OK' for x in rows))
assert len(rows)==50
assert sum(x['projection_equal'] for x in rows[:22])==10
assert sum(x['native']=='OK' and x['rust']=='ERR' for x in rows[:22])==12
assert all(x['projection_equal'] for x in rows if x['rust']=='OK')
print('Exact-matrix and accepted-projection assertions passed')
