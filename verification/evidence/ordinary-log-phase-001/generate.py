from pathlib import Path
p=Path(__file__).parent/'fixtures'
base='SecRuleEngine On\n'
for case,log,nolog in [('lower','log','nolog'),('mixed','lOg','nOlOg')]:
 def save(name,lines): (p/f'{name}-{case}.conf').write_text(base+'\n'.join(lines)+'\n')
 earlier='SecRule REQUEST_METHOD "@streq PUT" "id:987920,phase:1,pass,msg:\'earlier Persimmon\',setvar:tx.fruit=Persimmon"'
 default=f'SecDefaultAction "phase:1,pass,{nolog}"'
 save('earlier-default',[earlier,default])
 save('earlier-before',[default,earlier])
 save('earlier-explicit-log',[earlier.replace('pass,msg',f'pass,{log},msg'),default])
 save('earlier-explicit-nolog',[earlier.replace('pass,msg',f'pass,{nolog},msg'),f'SecDefaultAction "phase:1,pass,{log}"'])
 for mode in ['implicit','phase1','phase2']:
  phase='' if mode=='implicit' else ',phase:'+mode[-1]
  rows=[f'SecDefaultAction "phase:1,pass,{nolog}"',f'SecDefaultAction "phase:2,pass,{log}"', 'SecRule REQUEST_METHOD "@streq PUT" "id:987930,phase:1,pass,setvar:tx.fruit=Nectarine"', f'SecRule TX:fruit "@streq Nectarine" "id:987931{phase},pass,msg:\'Nectarine\',logdata:\'%{{TX.fruit}}\',setvar:tx.seen=Peach"']
  save('neighbor-'+mode,rows)
  save('neighbor-'+mode+'-explicit-log',rows[:-1]+[rows[-1].replace('pass,msg',f'pass,{log},msg')])
  reverse=[f'SecDefaultAction "phase:2,pass,{nolog}"',f'SecDefaultAction "phase:1,pass,{log}"', 'SecRule REQUEST_METHOD "@streq PUT" "id:987933,phase:2,pass,setvar:tx.fruit=Plum"',f'SecRule REQUEST_METHOD "@streq PUT" "id:987934{phase},pass,msg:\'Cherimoya\',setvar:tx.seen=Cherimoya"']
  save('reverse-'+mode,reverse)
 for placement in ['before','after']:
  for explicit in ['inherited','log','nolog']:
   flag='' if explicit=='inherited' else ','+(log if explicit=='log' else nolog)
   chain=[f'SecRule REQUEST_METHOD "@streq PUT" "id:987940,phase:1,pass{flag},msg:\'chain Mango\',setvar:tx.fruit=Mango,chain"','SecRule REQUEST_URI "@streq /fruit/jabuticaba" "setvar:tx.seen=Papaya"']
   save(f'chain-{placement}-{explicit}',[default]+chain if placement=='before' else chain+[default])
 save('known-answer',['SecRule REQUEST_METHOD "@streq PUT" "id:987901,phase:1,pass,log,msg:\'method Guava\'"','SecRule REQUEST_URI "@streq /fruit/jabuticaba" "id:987902,phase:1,pass,log,msg:\'uri Banana\'"'])
(p.parent/'inputs.tsv').write_text('transaction\tmethod\turi\tversion\tresponse_status\tresponse_version\trequest_body\tresponse_body\n1\tPUT\t/fruit/jabuticaba\t1.1\t200\tHTTP/1.1\tempty\tempty\n2\tPATCH\t/fruit/jabuticaba\t1.1\t200\tHTTP/1.1\tempty\tempty\n3\tPUT\t/fruit/jabuticaba\t1.1\t200\tHTTP/1.1\tempty\tempty\n')
