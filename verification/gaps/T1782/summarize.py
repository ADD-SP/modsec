from pathlib import Path
import csv,re
root=Path(__file__).parent
with (root/'summary.tsv').open('w') as out:
 w=csv.writer(out,delimiter='\t');w.writerow(['fixture','load','transaction','callbacks'])
 for p in sorted((root/'raw').glob('*.txt')):
  s=p.read_text();load=re.search(r'^load=([^ ]+)',s,re.M).group(1)
  txs=re.split(r'^transaction=(\d+)\n',s,flags=re.M)
  if len(txs)==1:w.writerow([p.stem,load,'none','']);continue
  for n,body in zip(txs[1::2],txs[2::2]):w.writerow([p.stem,load,n,'; '.join(l for l in body.splitlines() if l.startswith('callback'))])
