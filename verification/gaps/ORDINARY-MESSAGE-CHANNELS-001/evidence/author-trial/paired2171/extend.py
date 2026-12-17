from pathlib import Path
p=Path('/tmp/paired2171')
extra=[('apricot','auditlog,log'),('cherry','noauditlog,log'),('date','auditlog,nolog'),('kiwi','noauditlog,nolog')]
for mode in ['RelevantOnly','On','Off']:
 s=(p/f'{mode}.conf').read_text()
 for i,(fruit,flags) in enumerate(extra):
  for phase in [1,5]:s+=f'SecRule REQUEST_HEADERS:X-Harvest "@streq {fruit}" "id:{982000+i*10+phase},phase:{phase},pass,{flags},msg:\'fruit {fruit} p{phase}\',logdata:\'value=%{{TX.p{phase}}}\',setvar:TX.p{phase}=+1"\n'
 (p/f'Matrix-{mode}.conf').write_text(s)
(p/'matrix.tsv').write_text((p/'inputs.tsv').read_text()+''.join(f'{fruit}\tGET\t/basket/{fruit}\t{fruit}\n' for fruit,_ in extra))
