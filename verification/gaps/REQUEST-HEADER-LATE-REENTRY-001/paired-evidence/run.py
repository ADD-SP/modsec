#!/usr/bin/env python3
"""Run preserved fixtures; execute only freshly built clients, never archive binaries."""
from pathlib import Path
import subprocess,sys,json
p=Path(__file__).resolve().parent
stage=sys.argv[1] if len(sys.argv)>1 else 'before'
checkout=Path(sys.argv[2]) if len(sys.argv)>2 else p/'before'
expected=sys.argv[3] if len(sys.argv)>3 else '763d7dc245c96f0c47c5d949d7848ad4d4161c1e'
actual=subprocess.check_output(['git','rev-parse','HEAD'],cwd=checkout,text=True).strip()
assert actual==expected,(actual,expected)
(p/f'{stage}-endpoint.txt').write_text(actual+'\n')
raw=p/'raw'/stage;raw.mkdir(parents=True,exist_ok=True)
statuses=[]
for conf in ('public','counter','known'):
 for schedule in ('normal','early','late','twice'):
  for scheme in ('native','rust-default','rust-opt'):
   exe=p/'native' if scheme=='native' else checkout/'target/debug/examples/headerpairs2144'
   cmd=[str(exe),'fixtures/'+conf+'.conf','inputs.tsv',schedule]
   if scheme!='native': cmd.append(scheme.removeprefix('rust-'))
   prefix=raw/f'{scheme}-{conf}-{schedule}'
   with prefix.with_suffix('.txt').open('w') as out,prefix.with_suffix('.stderr').open('w') as err:
    r=subprocess.run(cmd,cwd=p,stdout=out,stderr=err)
   statuses.append(dict(scheme=scheme,config=conf,schedule=schedule,exit=r.returncode,command=cmd))
(p/f'{stage}-runs.json').write_text(json.dumps(statuses,indent=2)+'\n')
assert all(s['exit']==0 for s in statuses)
print(f'{stage}: {len(statuses)} invocations, all exits zero, four fresh transactions per invocation')
