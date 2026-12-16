from pathlib import Path
import json,re
p=Path(__file__).parent
summary={}
for f in sorted((p/'fixtures').glob('*.conf')):
 a=(p/'raw'/f'{f.name}.file.txt').read_text().splitlines()[1:]
 b=(p/'raw'/f'{f.name}.text.txt').read_text().splitlines()[1:]
 assert a==b, f'file/text mismatch: {f.name}'
 result={'load':a[0], 'groups':[x for x in a if x.startswith('group')], 'transactions':[]}
 for block in '\n'.join(a).split('tx=')[1:]:
  lines=block.splitlines(); phase1=block.split(' snapshot=phase1')[1].split(' phase2=')[0]
  result['transactions'].append({'input':lines[0], 'phase1':phase1.strip().splitlines()})
 summary[f.name]=result
assert 'a=pear;b=;c=lemon' in str(summary['open-readback.conf']['transactions'][0])
assert 'a=;b=;c=lemon' in str(summary['open-readback.conf']['transactions'][1])
assert '981100' not in str(summary['open-readback.conf']['transactions'])
assert 'a=pear;b=quince;c=lemon' in str(summary['open-plain-readback.conf']['transactions'][0])
assert '981100' not in str(summary['open-plain-readback.conf']['transactions'])
assert '981100' in str(summary['plain-completed.conf']['transactions'][0])
assert '981100' not in str(summary['plain-completed.conf']['transactions'][1])
assert '981100' not in str(summary['plain-completed.conf']['transactions'][3])
assert '981100' in str(summary['open-child-after-action.conf']['transactions'][0])
assert 'members=2' in str(summary['open-child-after-action.conf']['groups'])
assert '981100' not in str(summary['plain-lowercase-no-transform.conf']['transactions'][0])
assert '981100' in str(summary['transform-completed.conf']['transactions'][0])
(p/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(f'{len(summary)} fixtures file/text match; selected observed TX/group assertions pass; separate-call results deliberately not equated')
