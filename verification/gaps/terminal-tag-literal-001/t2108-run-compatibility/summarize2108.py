import json,pathlib,importlib.util
p=pathlib.Path('/tmp/t2108-evidence')
spec=importlib.util.spec_from_file_location('c',p/'compare.py');m=importlib.util.module_from_spec(spec)
# Import would run comparator; extract only parser definition.
exec((p/'compare.py').read_text().split('for stage in ')[0],m.__dict__)
n=m.parse(p/'after/public-native.raw');r=m.parse(p/'after/public-rust.raw');f=m.parse(p/'after/public-rust-file.raw')
no=lambda a:[x for x in a if not x.startswith('ORIGIN\t')]
rows=[]
for k in n:
 rows.append(dict(case=k,native=n[k][0],rust=r[k][0],rust_file=f[k][0],equal=no(n[k])==no(r[k]),file_equal=no(n[k])==no(f[k]),origin_equal=[x for x in n[k] if x.startswith('ORIGIN\t')]==[x for x in f[k] if x.startswith('ORIGIN\t')]))
for key,data in [('native',n),('rust',r),('rust-file',f)]: (p/('after/public-'+key+'.normalized.json')).write_text(json.dumps(data,indent=2)+'\n')
(p/'after/public-comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
print('public55',len(rows),'agree',sum(x['equal'] for x in rows),'native accepts',sum(x['native']=='LOAD\tOK' for x in rows),'rust accepts',sum(x['rust']=='LOAD\tOK' for x in rows));print('public differences',[x['case'] for x in rows if not x['equal']]);print('public origin mismatch accepted',[x['case'] for x in rows if x['rust_file']=='LOAD\tOK' and not x['origin_equal']])
b=json.loads((p/'before/comparison.json').read_text());a=json.loads((p/'after/comparison.json').read_text())
print('changed admission',[(x['case'],x['rust'],y['rust']) for x,y in zip(b,a) if x['rust']!=y['rust']]);assert [x['case'] for x in b]==[x['case'] for x in a]
print('accepted both changed',[(x['case']) for x,y in zip(b,a) if x['rust']=='LOAD\tOK' and not y['equal']])
