#!/usr/bin/env python3
import pathlib,subprocess,hashlib,json
root=pathlib.Path('/tmp/t1666-response-study'); out=root/'evidence'; commands=[]
t=(out/'rules.template').read_text()
for level in [4,0]: (out/f'level{level}.conf').write_text(t.replace('LEVEL',str(level)))
(out/'error.conf').write_text(t.replace('LEVEL','4')+'SecDebugLogLevel fruit\n')
for case,config,mode in [('ordinary','level4.conf','once'),('zero','level0.conf','once'),('repeat','level4.conf','repeat'),('error','error.conf','once')]:
 for role in ['native','before','after']:
  log=root/'debug.log'; log.unlink(missing_ok=True)
  binary=root/('native' if role=='native' else role+'-client')
  cmd=[str(binary),str(out/config),str(out/'inputs.txt'),mode]
  p=subprocess.run(cmd,capture_output=True,text=True)
  commands.append({'case':case,'role':role,'argv':cmd,'exit_code':p.returncode,'config_sha256':hashlib.sha256((out/config).read_bytes()).hexdigest(),'inputs_sha256':hashlib.sha256((out/'inputs.txt').read_bytes()).hexdigest()})
  (out/f'{case}.{role}.stdout').write_text(p.stdout); (out/f'{case}.{role}.stderr').write_text(p.stderr)
  (out/f'{case}.{role}.diagnostics').write_bytes(log.read_bytes() if log.exists() else b'')
  log.unlink(missing_ok=True)
(out/'commands.json').write_text(json.dumps(commands,indent=2)+'\n')
