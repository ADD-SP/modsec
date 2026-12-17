import json,pathlib
p=pathlib.Path('/tmp/p2083');(p/'fixtures').mkdir(parents=True,exist_ok=True)
cases=json.loads((p/'inputs.json').read_text())
for n,s in cases.items():(p/'fixtures'/f'{n}.conf').write_bytes(s.encode('ascii'))
(p/'manifest').write_text(''.join(f'{p}/fixtures/{n}.conf\n' for n in cases))

