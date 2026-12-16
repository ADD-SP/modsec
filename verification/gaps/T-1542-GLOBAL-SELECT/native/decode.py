from pathlib import Path
for p in sorted(Path('.').glob('*.raw')):
 print('\nFILE', p.name)
 for line in p.read_text().splitlines():
  if ' MSG_HEX ' in line:
   head, tail = line.split(' MSG_HEX ')
   msg, data = tail.split(' DATA_HEX ')
   print(head, 'MSG', repr(bytes.fromhex(msg)), 'DATA', repr(bytes.fromhex(data)))
  else:
   print(line)
