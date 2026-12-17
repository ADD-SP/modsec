import sys,re,json
from pathlib import Path
r=Path(sys.argv[1]); endpoint=Path(sys.argv[2]); report=[]
rust=(endpoint/'rust-public.txt').read_text(); native=(r/'before/native-public.txt').read_text()
for name,path,body in [x.split('\t') for x in (r/'inputs/cases.tsv').read_text().splitlines()]:
 raw=(r/'before'/f'native-{name}.log').read_bytes()
 # Keep stable host transaction IDs; normalize ONLY nondeterministic boundary and time.
 norm=re.sub(rb'---[A-Za-z0-9]+---([A-Z])--',rb'---fruitbnd---\1--',raw)
 norm=re.sub(rb'\[\d{2}/[A-Za-z]{3}/\d{4}:\d\d:\d\d:\d\d [+-]\d{4}\]',b'[17/Dec/2026:12:00:00 +0000]',norm)
 (endpoint/f'native-{name}.normalized').write_bytes(norm)
 chunks=re.split(rb'(?=---fruitbnd---A--\n)',norm)
 chunks=[b for b in chunks if b]
 for i,b in enumerate(chunks):
  tx=f'{name}-{i}'; target=endpoint/f'{tx}.serial'; receipt=next((x for x in rust.splitlines() if x.startswith(tx+' serial ')),None)
  nr=re.findall(r'^'+re.escape(tx)+r' message (\d+) (.*)$',native,re.M)
  rr=re.findall(r'^'+re.escape(tx)+r' message (\d+) Some\("(.*)"\)$',rust,re.M)
  item={'transaction':tx,'native_parts':[x.decode() for x in re.findall(rb'---fruitbnd---([A-Z])--',b)],'rust_receipt':receipt,'messages_native':nr,'messages_rust':rr,'message_observation_equal':nr==rr,'serial_observation_equal':target.exists() and target.read_bytes()==b}
  if target.exists():
   (endpoint/f'{tx}.normalized').write_bytes(target.read_bytes())
  else: item['serial_comparison']='unsupported receipt; no inferred Rust bytes'
  report.append(item)
(endpoint/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'transactions':len(report),'message_equal':sum(x['message_observation_equal'] for x in report),'serial_equal':sum(x['serial_observation_equal'] for x in report),'unsupported':sum('UnsupportedSection' in (x['rust_receipt'] or '') for x in report)}))
