from pathlib import Path
import subprocess
p=Path('/tmp/logging2120');(p/'raw').mkdir(exist_ok=True)
for mode in ['Off','On','RelevantOnly']:
 sink=p/'disposable-audit.log'
 if sink.exists(): sink.unlink()
 commands=[('native-'+mode,[str(p/'native'),str(p/f'{mode}.conf'),str(p/'inputs.tsv'),'final'])]
 commands += [(f'before-{mode}-{track}',['/tmp/logging2120/target-before/debug/examples/logging2120',str(p/f'{mode}.conf'),str(p/'inputs.tsv'),track]) for track in ['final','prefinal']]
 for name,cmd in commands:
  with (p/'raw'/f'{name}.jsonl').open('w') as out,(p/'raw'/f'{name}.stderr').open('w') as err:
   run=subprocess.run(cmd,stdout=out,stderr=err);print(name,run.returncode)
  if name.startswith('native') and sink.exists():sink.rename(p/'raw'/f'{name}.audit')
