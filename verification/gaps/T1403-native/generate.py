from pathlib import Path
out=['SecRuleEngine On','SecRequestBodyAccess Off','SecResponseBodyAccess Off','SecAuditEngine Off']
i=140300
for phase in (1,3,5):
 for coll in ('REQUEST_HEADERS_NAMES','RESPONSE_HEADERS_NAMES'):
  for key in ('X-Fruit','x-fruit','X-Color','X-Missing'):
   i+=1
   token=f'{coll}:{key}'
   label=f'p{phase}/{token}'
   out.append(f'SecAction "id:{i},phase:{phase},pass,log,msg:\'{label}=<%{{{token}}}>\',logdata:\'<%{{{token}}}>\',setvar:\'tx.fruit=%{{{token}}}\'"')
   i+=1
   out.append(f'SecAction "id:{i},phase:{phase},pass,log,msg:\'{label}/read=<%{{TX.fruit}}>\',logdata:\'<%{{TX.fruit}}>\'"')
  for key in ('X-Fruit','X-Color','X-Missing'):
   for expect in (('X-Fruit','x-Color') if coll == 'REQUEST_HEADERS_NAMES' else ('X-Fruit','x-Color','X-FRUIT','X-color')):
    i+=1
    out.append(f'SecRule {coll}:{key} "@streq {expect}" "id:{i},phase:{phase},pass,log,t:none,msg:\'p{phase}/direct/{coll}:{key}={expect}\'"')
Path('/tmp/t1403-native/shared.conf').write_text('\n'.join(out)+'\n')
