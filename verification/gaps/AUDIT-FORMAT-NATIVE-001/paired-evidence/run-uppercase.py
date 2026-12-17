from pathlib import Path
import subprocess,sys,os,json,hashlib
p=Path('/tmp/t2125-evidence');stage='after-ba41-uppercase';checkout=Path('/tmp/t2125-after-ba41');out=p/stage;out.mkdir(exist_ok=True)
head=subprocess.check_output(['git','-C',str(checkout),'rev-parse','HEAD'],text=True).strip()
assert head=='ba41e16685d0396607d563da46641826fb3ff58c'
(out/'revision.txt').write_text(head+'\n');records=[]
cfg=p/'fixtures/directive-upper.conf';d=out/cfg.stem;d.mkdir(exist_ok=True)
for engine,binary in [('native',str(p/'build/native')),('rust',str(checkout/'target/debug/examples/format_probe'))]:
 sink=p/'destination.log';sink.unlink(missing_ok=True)
 args=[binary,str(cfg),str(p/'inputs.tsv')]+([str(d)] if engine=='rust' else [])
 result=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,env={**os.environ,'TZ':'UTC0'})
 (d/f'{engine}.stdout').write_bytes(result.stdout);(d/f'{engine}.stderr').write_bytes(result.stderr)
 exists=sink.exists();data=sink.read_bytes() if exists else b'';(d/f'{engine}.physical').write_bytes(data)
 records.append(dict(case=cfg.stem,engine=engine,command=args,exit=result.returncode,sink_exists=exists,sink_bytes=len(data),config_sha256=hashlib.sha256(cfg.read_bytes()).hexdigest()))
 sink.unlink(missing_ok=True)
(out/'runs.json').write_text(json.dumps(records,indent=2)+'\n')
assert all(r['exit']==0 for r in records)
