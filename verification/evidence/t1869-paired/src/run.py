import json, subprocess
from pathlib import Path
base=Path('/tmp/t1869-evidence')
rows=[]
for case in json.loads((base/'manifest.json').read_text()):
    name=case['case']; row={'case':name}
    for impl,exe in [('native','/tmp/t1869-build/native'),('before','/tmp/t1869-build/before/target/debug/examples/ancestry_evidence'),('after','/tmp/t1869-build/after/target/debug/examples/ancestry_evidence')]:
        p=subprocess.run([exe,case['input'],case['method']],capture_output=True)
        (base/'raw'/f'{name}.{impl}.stdout').write_bytes(p.stdout)
        (base/'raw'/f'{name}.{impl}.stderr').write_bytes(p.stderr)
        s=p.stdout.decode(); lines=s.splitlines(); accepted=(next(x for x in lines if x.startswith('LOAD ')) not in ('LOAD ERROR','LOAD -1'))
        # Phase success encodings differ. All message/data and TX values remain exact byte hex and ordered.
        row[impl]={'exit':p.returncode,'accepted':accepted,'observations':[x for x in lines if x.startswith(('MSG ','VALUE '))],'phase':[x for x in lines if x.startswith('TX ')]}
    for impl in ['before','after']:
        row[impl+'_equal']=row[impl]['accepted']==row['native']['accepted'] and row[impl]['observations']==row['native']['observations']
    rows.append(row)
(base/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
(base/'summary.tsv').write_text('case\tnative_accept\tbefore_equal\tafter_equal\n'+''.join(f"{r['case']}\t{r['native']['accepted']}\t{r['before_equal']}\t{r['after_equal']}\n" for r in rows))
print('CASES',len(rows),'before_equal',sum(r['before_equal'] for r in rows),'after_equal',sum(r['after_equal'] for r in rows))
for r in rows:
    if not r['before_equal'] or not r['after_equal']: print(r['case'],r['before_equal'],r['after_equal'])
