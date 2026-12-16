from pathlib import Path
import json
d=Path('/tmp/paired1981')
summary={}
for config in ('selected','disabled','minimal','minimal-disabled','isolated'):
    normalized={}
    for client in ('native','rust'):
        raw=(d/f'{config}-{client}.out').read_text().splitlines()
        normalized[client]=[l for l in raw if l.startswith(('CASE ','STATUS ','MSG '))]
        (d/f'{config}-{client}.normalized').write_text('\n'.join(normalized[client])+'\n')
        if client=='native':
            assert raw[0]=='VERSION ModSecurity v3.0.17 (Linux)'
            assert any(l.startswith('LOAD ') and int(l.split()[1])>0 for l in raw)
            assert all(l.rsplit(' ',1)[1]=='1' for l in raw if l.startswith(('CONNECTION ','URI ','P1 ','P2 ','P3 ','P4 ','P5 ','APPEND ')))
        else:
            assert raw[0]=='LOAD accepted'
            assert all(l.endswith('Ok(Continue)') for l in raw if l.startswith(('P1 ','P2 ','P3 ','P4 ','P5 ')))
    a,b=normalized['native'],normalized['rust']
    summary[config]={'rows':sum(l.startswith('CASE ') for l in a),'ordered_equal':a==b}
    assert a==b,config
(d/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
