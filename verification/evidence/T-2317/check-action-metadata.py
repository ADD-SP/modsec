from pathlib import Path
root=Path(__file__).resolve().parent
count=0
for p in sorted((root/'inputs').glob('*.conf')):
 before=(root/'raw/before'/(p.stem+'.rust.txt')).read_text().splitlines()
 after=(root/'raw/after'/(p.stem+'.rust.txt')).read_text().splitlines()
 expected=[(line.split('|')[1],line.split('|')[4]) for line in before if line.startswith('message|')]
 actual=[tuple(line.split('|')[1:]) for line in after if line.startswith('action_severity|')]
 assert actual==expected,p.name
 count+=len(actual)
print(f'{count} optional action severity fields unchanged from BEFORE; public message projection compared separately')
