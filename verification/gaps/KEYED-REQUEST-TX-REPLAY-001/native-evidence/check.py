from pathlib import Path
p=Path(__file__).parent
cases={}
for row in p.joinpath('inputs.tsv').read_text().splitlines():
 f=row.split('\t');cases[f[0]]=list(zip(f[1::2],f[2::2]))
for mode in ['none','lowercase']:
 rows={};lines=p.joinpath(mode+'.out').read_text().splitlines()
 for line in lines:
  f=line.split('\t')
  if f[0]=='MESSAGE':rows[f[1],int(f[2])]=f[4]
 assert len(rows)==114
 for case,headers in cases.items():
  hs=[(k,v.lower() if mode=='lowercase' else v) for k,v in headers if k.lower()=='x-pear-basket']
  assert (case,71000) in rows and (case,71001) not in rows and (case,71999) in rows
  for base,stem in [(71120,'fruit'),(71220,'upper')]:
   assert rows[case,base+3]==f'n=TX:{stem}hits;v={len(hs)}'
   trace='Begin'+''.join('|REQUEST_HEADERS:'+k+':'+v for k,v in hs[::-1])
   assert rows[case,base+4]==f'n=TX:{stem}trace;v={trace}'
   if hs:
    k,v=hs[0]
    assert rows[case,base]==f'n=REQUEST_HEADERS:{k};v={v}'
    assert rows[case,base+1]==f'n=TX:{stem}n;v=REQUEST_HEADERS:{k}'
    assert rows[case,base+2]==f'n=TX:{stem}v;v={v}'
   else:
    assert all((case,base+x) not in rows for x in range(3))
 print(mode+': 10 transactions, 114 messages; exact direct, TX, hits, trace assertions passed')
