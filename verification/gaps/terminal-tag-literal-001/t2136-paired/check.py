import json,pathlib,re,collections
p=pathlib.Path('/tmp/t2136-pair')
def parse(name,origin=True):
 out={}
 for line in (p/name).read_text().splitlines():
  fields=line.split('\t');kind=fields[0]
  if kind=='FILE':key=pathlib.Path(fields[1]).stem;out[key]=[]
  if kind in {'LOAD','TX','COUNT','MSG','TAG'} or (origin and kind=='ORIGIN'):out[key].append(line)
 return out
n=parse('native.raw');src=json.loads((p/'inputs.json').read_text());rows=[]
for stage in ['before','after']:
 if not (p/(stage+'-file.raw')).exists():continue
 f=parse(stage+'-file.raw');t=parse(stage+'-text.raw',False);nt=parse('native.raw',False)
 for label,records in [('native',n),(stage+'-file',f),(stage+'-text',t)]:
  (p/(label+'.normalized.json')).write_text(json.dumps(records,indent=2)+'\n')
 for k in n:
  rows.append({'revision':stage,'case':k,'native_accept':'LOAD\tOK' in n[k],'rust_file_accept':'LOAD\tOK' in f[k],'rust_text_accept':'LOAD\tOK' in t[k],'file_equal':n[k]==f[k],'text_equal':nt[k]==t[k]})
  # Each admitted fixture must retain every complete source declaration. Open suffix cases contain no later declarations.
  ids=re.findall(r'\bid:(\d+)',src[k])
  for label,obs in [('native',n[k]),('rust-file',f[k]),('rust-text',t[k])]:
   if 'LOAD\tOK' not in obs:continue
   got=[x.split('\t')[3] for x in obs if x.startswith('MSG\t1\t')]
   counts=[int(x.split('\t')[2]) for x in obs if x.startswith('COUNT\t1\t')]
   if k=='fresh-kat':assert got==['213001','213005','213005','213001','213005','213005'] and counts==[2,1,2,1]
   else:assert got==ids*2 and counts==[len(ids),0,len(ids),0],(stage,k,label,got,ids,counts)
  assert parse(stage+'-file.raw',False)[k]==t[k],(stage,k,'public load paths disagree')
 print(stage,'cases',len(n),'native_accept',sum('LOAD\tOK' in v for v in n.values()),'rust_accept',sum('LOAD\tOK' in v for v in f.values()),'full_ordered_file_agreement',sum(n[k]==f[k] for k in n))
 for row in rows:
  if row['revision']==stage and not row['file_equal']:print(json.dumps(row))
(p/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
print('ASSERTIONS PASS: retained declaration IDs/order, fresh transaction counts, KAT, both Rust load paths')
# Host returns retained raw, not compared numerically between unlike APIs.
for path in ['native.raw','before-file.raw','before-text.raw','after-file.raw','after-text.raw']:
 if (p/path).exists():print(path,dict(collections.Counter(x for x in (p/path).read_text().splitlines() if x.startswith(('RETURN\t','URI_RETURN\t')))))
