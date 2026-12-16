from pathlib import Path
import subprocess,json,hashlib
p=Path(__file__).resolve().parent
b=Path('/tmp/t1656-build')
clients={'native':b/'native','before':b/'target-before/debug/examples/paired','after':b/'target-current/debug/examples/paired'}
report={}
for f in sorted((p/'fixtures').glob('*.conf')):
 report[f.name]={'sha256':hashlib.sha256(f.read_bytes()).hexdigest()}
 for name,exe in clients.items():
  r=subprocess.run([str(exe),str(f),str(p/'transactions.tsv')],capture_output=True,text=True)
  (p/'raw'/f'{f.stem}.{name}.out').write_text(r.stdout)
  (p/'raw'/f'{f.stem}.{name}.err').write_text(r.stderr)
  if r.returncode:raise RuntimeError((f,name,r.returncode))
  lines=r.stdout.splitlines();load=next(s[5:] for s in lines if s.startswith('load='))
  cases={};phases={};case=None
  for line in lines:
   if line.startswith('case='):case=line[5:];cases[case]=[];phases[case]=[]
   if line.startswith(('message=','tx=')):cases[case].append(line)
   if line.startswith(('p1=','p2=','p3=','p4=','p5=')):phases[case].append(line.split('=')[0]+'=success' if line.split('=')[1] in ['1','Continue'] else line)
   if line.startswith('transaction=Err'):phases[case].append(line)
  report[f.name][name]={'load':load,'cases':cases,'phases':phases}
for row in report.values():
 for name in ['before','after']:
  row[name]['matches_native']=row[name]['load']==row['native']['load'] and row[name]['cases']==row['native']['cases'] and row[name]['phases']==row['native']['phases']
(p/'normalized.json').write_text(json.dumps(report,indent=2))
for name in ['before','after']:
 print(name,'load matches',sum(r[name]['load']==r['native']['load'] for r in report.values()),'/',len(report))
 print(name,'full matches',sum(r[name]['matches_native'] for r in report.values()),'/',len(report))
 print('mismatches',[(f,r['native']['load'],r[name]['load']) for f,r in report.items() if not r[name]['matches_native']])
