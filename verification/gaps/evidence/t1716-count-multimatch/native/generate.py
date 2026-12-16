from pathlib import Path
p=Path(__file__).parent
rules=['SecRuleEngine On','SecRequestBodyAccess On','SecResponseBodyAccess Off','SecAuditEngine Off']
keys=[]; rows=[]; i=1000
for target,phase in [('ARGS_GET',1),('ARGS_POST',2),('ARGS_POST',1)]:
 for count in range(3):
  original=str(count); middle=['MA==','MQ==','Mg=='][count]; final=middle.lower()
  modes=[
   ('original',original,'t:base64Encode,t:lowercase',True,'streq'),
   ('intermediate',middle,'t:base64Encode,t:lowercase',True,'streq'),
   ('final',final,'t:base64Encode,t:lowercase',True,'streq'),
   ('miss','pear','t:base64Encode,t:lowercase',True,'streq'),
   ('off-original',original,'t:base64Encode,t:lowercase',False,'streq'),
   ('off-intermediate',middle,'t:base64Encode,t:lowercase',False,'streq'),
   ('off-final',final,'t:base64Encode,t:lowercase',False,'streq'),
   ('reset',original,'t:base64Encode,t:none,t:lowercase',True,'streq'),
   ('none',original,'t:none',True,'streq'),
   ('unchanged',original,'t:lowercase,t:lowercase',True,'streq'),
   ('repeat',original,'t:hexEncode,t:hexEncode',True,'contains'),
  ]
  for mode,value,trans,mm,op in modes:
   i+=3; key=f'fruit{i}'; keys.append(key)
   rules += [f'SecAction "id:{i},phase:{phase},pass,nolog,setvar:tx.{key}=0"',
    f'SecRule &{target}:apple "@{op} {value}" "id:{i+1},phase:{phase},pass,log,t:none,{trans}'+(',multiMatch' if mm else '')+f",msg:'apple',logdata:'pear',setvar:tx.{key}=+1"+'"',
    f"""SecRule TX:{key} "@ge 0" "id:{i+2},phase:{phase},pass,log,t:none,msg:'plum',logdata:'%{{tx.{key}}}'" """.rstrip()]
   rows.append(f'{i+1}\t{key}\t{target}\t{phase}\t{count}\t{mode}\t{op}\t{value}\t{trans}\t{mm}')
(p/'rules.conf').write_text('\n'.join(rules)+'\n')
(p/'keys.txt').write_text('\n'.join(keys)+'\n')
(p/'cases.tsv').write_text('rule_id\tkey\ttarget\tphase\tcount\tmode\top\toperand\ttransforms\tmultiMatch\n'+'\n'.join(rows)+'\n')
(p/'inputs.tsv').write_text('zero\tPOST\t/fruit?pear=plum\tpear=plum\nsingle\tPOST\t/fruit?apple=pear\tapple=pear\nduplicate\tPOST\t/fruit?apple=pear&apple=plum\tapple=pear&apple=plum\nfresh-zero\tPOST\t/fruit?pear=plum\tpear=plum\n')
