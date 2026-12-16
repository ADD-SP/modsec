from pathlib import Path
import re
p=Path(__file__).parent
rows=['case\ttransaction\thit_headers\treadback_body\tlater_body\tunexpected_body\tretained_body_ids']
for path in sorted((p/'raw').glob('*.txt')):
 if path.name=='build.txt': continue
 for block in re.split(r'(?m)^TX ',path.read_text())[1:]:
  num=block.split()[0]
  head=next(x for x in block.splitlines() if x.startswith('READ headers'))
  body=next(x for x in block.splitlines() if x.startswith('READ body'))
  def val(s,key): return re.search(r'TX:'+key+r'="([^"]*)"',s).group(1)
  ids=','.join(re.findall(r'(?m)^RETAINED_BODY id=(\d+)',block))
  rows.append('\t'.join([path.stem,num,val(head,'hit'),val(body,'readback'),val(body,'later'),val(body,'unexpected'),ids]))
(p/'summary.tsv').write_text('\n'.join(rows)+'\n')
print('\n'.join(x for x in rows if '\t2\t' in x or x.startswith('case')))
