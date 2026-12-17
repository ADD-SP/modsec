import pathlib,json,sys
p=pathlib.Path(__file__).resolve().parent
def parse(path):
 out={}
 for line in path.read_text().splitlines():
  f=line.split('\t')
  if f[0]=='FILE':key=pathlib.Path(f[1]).stem;out[key]=[]
  elif f[0] in ('LOAD','TX','COUNT','MSG','TAG','ORIGIN'):out[key].append(line)
 return out
for stage in sys.argv[1:] or ['before']:
 d=p/stage
 outputs={name:parse(d/(name+'.raw')) for name in ('native','rust','rust-file')}
 for name,data in outputs.items():(d/(name+'.normalized.json')).write_text(json.dumps(data,indent=2)+'\n')
 rows=[]
 for key,n in outputs['native'].items():
  r=outputs['rust'][key];rf=outputs['rust-file'][key]
  without=lambda records:[x for x in records if not x.startswith('ORIGIN\t')]
  rows.append(dict(case=key,native=n[0],rust=r[0],rust_file=rf[0],equal=without(n)==without(r),file_equal=without(n)==without(rf),origin_equal=[x for x in n if x.startswith('ORIGIN\t')]==[x for x in rf if x.startswith('ORIGIN\t')]))
 (d/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
 print(stage,'cases',len(rows),'agreement',sum(x['equal'] for x in rows),'native accepts',sum(x['native']=='LOAD\tOK' for x in rows),'rust accepts',sum(x['rust']=='LOAD\tOK' for x in rows),'rust-file accepts',sum(x['rust_file']=='LOAD\tOK' for x in rows))
 print('accepted mismatches',[x['case'] for x in rows if x['rust']=='LOAD\tOK' and not x['equal']])
 print('origin mismatch accepted file',[x['case'] for x in rows if x['rust_file']=='LOAD\tOK' and not x['origin_equal']])
 print('differing',[(x['case'],x['native'],x['rust']) for x in rows if not x['equal']])
 # Assertions are adapter consistency checks, not engine-compatibility assertions.
 assert len(rows)==77
 assert all(x['rust']==x['rust_file'] for x in rows)
 assert all(x['equal']==x['file_equal'] for x in rows)
 print('adapter consistency assertions passed')
