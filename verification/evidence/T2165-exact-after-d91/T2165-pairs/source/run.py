import subprocess,sys
from pathlib import Path
p=Path(__file__).resolve().parent.parent
binary,label=sys.argv[1:]
for rule in sorted((p/'inputs').glob('*.conf')):
    inp=p/'inputs'/('basket.uris' if rule.stem=='altered' else 'crate.uris')
    with (p/'results'/f'{label}-{rule.stem}.raw').open('w') as out, (p/'results'/f'{label}-{rule.stem}.stderr').open('w') as err:
        subprocess.run([binary,str(rule),str(inp)],stdout=out,stderr=err,check=True)
