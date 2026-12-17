from pathlib import Path
import sys,subprocess,json,hashlib,difflib
p=Path(__file__).parent
label=sys.argv[1];rust=sys.argv[2];out=p/label;out.mkdir(exist_ok=True)
summary=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 if f.stem.startswith('query'): continue
 inp=p/'fixtures'/('public.tsv' if f.stem.startswith('public') else 'form.tsv' if f.stem.startswith('form') else 'query.tsv')
 def identity():return [dict(path=str(x),inode=x.stat().st_ino,dev=x.stat().st_dev,sha256=hashlib.sha256(x.read_bytes()).hexdigest()) for x in [f,inp]]
 before=identity();streams={};codes={}
 for engine,exe in [('native',str(p.parent/'bin/native')),('rust',rust)]:
  cmd=[exe,str(f),str(inp)]
  r=subprocess.run(cmd,capture_output=True,text=True);codes[engine]=r.returncode
  for ext,val in [('stdout',r.stdout),('stderr',r.stderr)]: (out/f'{f.stem}.{engine}.{ext}').write_text(val)
  streams[engine]=[s for s in r.stdout.splitlines() if s.startswith('OBS ')]
  (out/f'{f.stem}.{engine}.obs').write_text('\n'.join(streams[engine])+'\n')
  with (out/'commands.jsonl').open('a') as log:log.write(json.dumps(dict(argv=cmd,exit=r.returncode))+'\n')
 assert before==identity()
 diff='\n'.join(difflib.unified_diff(streams['native'],streams['rust'],fromfile='native',tofile='rust',lineterm=''))
 (out/f'{f.stem}.diff').write_text(diff+'\n')
 row=dict(fixture=f.name,identity=before,exit=codes,rows={k:len(v) for k,v in streams.items()},equal=streams['native']==streams['rust'])
 summary.append(row);print(row['fixture'],codes,row['rows'],row['equal'])
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
