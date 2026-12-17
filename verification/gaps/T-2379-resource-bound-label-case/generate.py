from pathlib import Path
import re,hashlib,json
r=Path(__file__).parent
body=(r/'public-comment.md').read_text(); exact=re.search(r'```apache\n(.*?)```',body,re.S)[1]
(r/'public-exact.conf').write_text(exact)
assert (r/'public-exact.conf').read_text()==exact
(r/'public-hash.txt').write_text('comment7806366295 fenced apache UTF-8 SHA256 '+hashlib.sha256(exact.encode()).hexdigest()+'\n')
(r/'cases.tsv').write_text(''.join(f'{i}\t{m}\t{u}\n' for i,(m,u) in enumerate([('GET','/orchard-box?rind=stone'),('POST','/orchard-box?RIND=stone&rind=peel'),('GET','/orchard-box?rind=stone'),('PUT','/orchard-box?RIND=stone&rind=peel'),('GET','/orchard-box?rind=stone'),('HEAD','/orchard-box?rind=stone'),('POST','/orchard-box?rind=stone')],1)))
configs={'public-exact':exact,'public-unrelated':exact.replace('CitrusCrate','tropicalCrate'),'reversed':exact.replace('citrusCrate','TMP').replace('CitrusCrate','citrusCrate').replace('TMP','CitrusCrate'),'altered':exact.replace('citrusCrate','pomeloBin').replace('CitrusCrate','POMELOBIN').replace('rind','kernel').replace('medlar','salak').replace('damson','feijoa')}
# Add controls under same ordered public transaction sequence. HEAD selects unrelated key,
# PUT changes rind only, preserving kernel previously written under case-related label.
control=exact.replace('id:937403,phase:1,pass,nolog,setvar:RESOURCE.rind=medlar','id:937403,phase:1,pass,nolog,setvar:RESOURCE.rind=medlar,setvar:RESOURCE.kernel=salak')
control=control.replace('SecRule REQUEST_METHOD "@streq POST"', 'SecRule REQUEST_METHOD "@streq HEAD" "id:937408,phase:1,pass,nolog,setrsc:tropicalCrate"\nSecRule REQUEST_METHOD "@streq POST"',1)
control+='SecRule RESOURCE:kernel "@streq salak" "id:937409,phase:1,pass,log,msg:\'retained\',logdata:\'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}\'"\n'
control+='SecRule RESOURCE:missing "@streq salak" "id:937410,phase:1,pass,log,msg:\'absent\'"\n'
control+='SecRule RESOURCE:rind "@streq wrongfruit" "id:937411,phase:1,pass,log,msg:\'nonmatch\'"\n'
control+='SecRule REQUEST_URI "@beginsWith /orchard-box" "id:937412,phase:1,pass,log,msg:\'uri\',logdata:\'%{MATCHED_VAR}\'"\n'
control+='SecRule REQUEST_METHOD "@streq POST" "id:937413,phase:1,pass,log,msg:\'method\',logdata:\'%{MATCHED_VAR}\'"\n'
configs['retained']=control
configs['member-case']=control.replace('setvar:RESOURCE.rind=damson','setvar:RESOURCE.RIND=damson')
for name,c in configs.items():(r/(name+'.conf')).write_text(c)
(r/'configs.txt').write_text('\n'.join(configs)+'\n')
