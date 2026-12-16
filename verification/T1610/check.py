from pathlib import Path
import re
for ending,label,ids in [('lf','506c756d',[82930,82931]),('crlf','506c756d0d',[82930])]:
 for mode in ['memory','file']:
  for suffix in ['', '-root']:
   f=Path('raw')/f'{ending}-{mode}{suffix}.stdout'
   text=f.read_text()
   assert f'label_set=1 label_hex={label}\n' in text
   assert text.count('load=3 error_hex=\n')==1
   blocks=text.split('tx=')[1:]
   assert len(blocks)==2
   for i,block in enumerate(blocks):
    assert block.startswith(f'{i} uri=1 request_headers=1\n')
    actual=[int(line.split()[1].split('=')[1]) for line in block.splitlines() if line.startswith('event ')]
    assert actual==ids,(f,actual)
   raw_ids=[int(x) for x in re.findall(r'\[id "(\d+)"\]',f.with_suffix('.stderr').read_text())]
   assert raw_ids==ids*2,(f,raw_ids)
print('PASS: 8 accepted loads; 16 fresh transactions; label bytes and ordered public message/default-log IDs match recorded results.')
