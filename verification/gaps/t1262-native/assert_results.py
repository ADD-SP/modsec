from pathlib import Path
import re
expected = {'exact.json':'0','extra.json':'1','plain.txt':'0','normal.form':'','extra.form':''}
for name, value in expected.items():
    text=Path(name+'.out').read_text()
    assert 'runtime=ModSecurity v3.0.17 (Linux)' in text
    assert 'load=37\n' in text
    for api in ['connection','uri','request_headers','append','request_body','response_headers','response_body']:
        assert api+'=1\n' in text, (name,api)
    assert 'intervention=0 status=200 disruptive=0' in text
    found={}
    for line in text.splitlines():
        m=re.fullmatch(r'marker id=(\d+) phase=(\d+) msg=\[(.*?)\] data=\[(.*?)\]',line)
        if m:
            _,phase,label,data=m.groups()
            found[label]=(int(phase),data)
    for phase in (1,2,3):
        val='' if phase==1 else value
        assert found[f'snapshot-p{phase}']==(phase,f'E={val};P={val}'), (name,phase,found)
        for label in ('E','P'):
            assert f'{label}-present-p{phase}' in found
            assert f'{label}-absent-p{phase}' not in found
            assert (f'{label}-empty-p{phase}' in found)==(val=='')
            for literal in ('0','1'):
                assert (f'{label}-value-{literal}-p{phase}' in found)==(val==literal)
    for phase in (2,3):
        assert (f'three-args-p{phase}' in found)==(name!='plain.txt')
    print(name+': API returns, singleton counts, empty/0/1 predicates, macro snapshots and later-phase retention PASS')
