from pathlib import Path
import shlex
p=Path(__file__).parent
count=0
for raw in sorted(p.glob('*.raw')):
    blocks=raw.read_text().split('transaction ')[1:]
    assert len(blocks)==6, raw
    for block in blocks:
        rows=[shlex.split(line) for line in block.splitlines()]
        members=int(rows[0][2])
        c=members if raw.stem.startswith(('headers','names')) else int(members>0)
        p1=[int(r[1]) for r in rows if r[0]=='p1_message']
        p2=[int(r[1]) for r in rows if r[0]=='p2_retained']
        if 'retention' in raw.stem:
            expected=[400,401] if c==1 else []
            later=[402] if c==1 else []
        else:
            expected={0:[200,220,300],1:[201,209,211,212,221,224,227,280,300],2:[202,222,300]}[c]
            later=[301]
        assert p1==expected,(raw,rows[0],p1,expected)
        assert p2==expected+later,(raw,rows[0],p2,expected+later)
        assert ['intervention','0','status','200','disruptive','0'] in rows
        assert ['phase2_return','1'] in rows
        assert all(r[-1]=='1' for r in rows[:1])
        count+=1
    assert all(line.startswith('Server log callback is not set -- ') for line in raw.with_suffix('.stderr').read_text().splitlines()), raw
print(f'PASS: {count} native transaction observations in 10 fixture/ruleset runs; exact ordered retained rule IDs and nonintervention.')
