from pathlib import Path
p=Path(__file__).parent
bindings={'bare':'%{REQUEST_HEADERS:X-Bucket}','prefix':'fruit-%{REQUEST_HEADERS:X-Bucket}','mixed':'%{request_headers:x-bUcKeT}','literal':'apple','tx':'%{TX.bucket}'}
for name,binding in bindings.items():
 s='SecRuleEngine On\n'
 if name=='tx':s+='SecAction "id:88199,phase:1,pass,nolog,setvar:TX.bucket=apple"\n'
 s+=f'SecAction "id:88201,phase:1,pass,nolog,initcol:resource={binding}"\n'
 s+='SecRule REQUEST_METHOD "@streq POST" "id:88202,phase:1,pass,nolog,setvar:RESOURCE.label=plum"\n'
 s+='SecRule REQUEST_METHOD "@streq DELETE" "id:88203,phase:1,pass,nolog,setvar:!RESOURCE.label"\n'
 s+='SecRule RESOURCE:label "@streq plum" "id:88204,phase:1,pass,log,msg:\'plum-visible\'"\n'
 s+='SecRule &RESOURCE:label "@eq 0" "id:88205,phase:1,pass,log,msg:\'label-absent\'"\n'
 s+='SecAction "id:88206,phase:2,pass,log,msg:\'body-reached\'"\n'
 (p/f'{name}.conf').write_text(s)
(p/'cases.txt').write_text('\n'.join(bindings)+'\n')
(p/'inputs.tsv').write_text('''absent-write\tPOST\t-
absent-read\tGET\t-
absent-clear\tDELETE\t-
absent-after-clear\tGET\t-
empty-write\tPOST\tX-Bucket=
empty-clear\tDELETE\tX-Bucket=
empty-after-clear\tGET\tX-Bucket=
named-write\tPOST\tX-Bucket=pear
named-read\tGET\tX-Bucket=pear
named-clear\tDELETE\tX-Bucket=pear
named-after-clear\tGET\tX-Bucket=pear
repeated-write\tPOST\tX-Bucket=pear|x-bucket=
repeated-clear\tDELETE\tX-Bucket=pear|x-bucket=
repeated-after-clear\tGET\tX-Bucket=pear|x-bucket=
''')
