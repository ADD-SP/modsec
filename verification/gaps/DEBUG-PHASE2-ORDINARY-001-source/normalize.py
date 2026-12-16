from pathlib import Path
import json,re,sys
src,run=map(Path,sys.argv[1:])
report={}
for case in ('ordinary','labels','zero'):
    for client in ('native','rust'):
        log=(run/'out'/f'{case}.{client}.private-debug.log').read_text().splitlines()
        if client=='native':
            selected=[]; events=[]; rule=None
            for l in log:
                if not any(k in l for k in ('Executing operator','Rule returned','Starting phase')): continue
                tx=re.search(r'\[(fruit-tx[123])\]',l).group(1)
                payload='[4] '+l.split('[4] ',1)[1]
                selected.append(f'{tx} {payload}')
                if 'Executing operator' in payload: rule=int(re.search(r'Rule: (\d+)',payload).group(1))
                if 'Rule returned' in payload: events.append({'tx':int(tx[-1]),'phase':2,'rule':rule,'matched':'returned 1' in payload})
            (src/f'{case}.{client}.diagnostics').write_text('\n'.join(selected)+'\n')
        else:
            events=[]
            for l in log:
                m=re.fullmatch(r'transaction:(\d+) rule_evaluated:phase:(\d+):rule:(\d+):matched:(true|false)',l)
                if m: events.append(dict(tx=int(m[1]),phase=int(m[2]),rule=int(m[3]),matched=m[4]=='true'))
        out=(src/f'{case}.{client}.stdout').read_text().splitlines()
        report[f'{case}.{client}']={'diagnostic_evaluations':events,'host_callback_count':sum(l.startswith('HOST ') for l in out),'retained_count':sum(l.startswith('RETAIN ') for l in out),'phase2_call_count':sum(l.startswith('CALL ') and 'phase=2' in l for l in out)}
    assert report[f'{case}.native']==report[f'{case}.rust']
(src/'normalized.json').write_text(json.dumps(report,indent=2)+'\n')
