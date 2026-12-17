from pathlib import Path
p=Path(__file__).parent
base='''SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:921001,phase:1,pass,log,msg:'method-get'"
%s
SecAction "id:921003,phase:1,pass,log,msg:'before',logdata:'label=%%{RESOURCE:label}'"
SecRule REQUEST_METHOD "@streq POST" "id:921004,phase:1,pass,log,setvar:resource.label=plum,msg:'write'"
SecRule RESOURCE:label "@streq plum" "id:921005,phase:1,pass,log,msg:'visible-plum'"
SecAction "id:921006,phase:2,pass,log,msg:'later',logdata:'label=%%{RESOURCE:label}'"
'''
forms={'bare':'%{REQUEST_HEADERS:X-Bucket}','prefix':'fruit-%{REQUEST_HEADERS:X-Bucket}','mixed':'fruit-%{REQUEST_HEADERS:x-bUcKeT}','literal':'fruit-quince','tx':'fruit-%{TX.bucket}'}
for name,key in forms.items():
    init='SecAction "id:921002,phase:1,pass,log,initcol:resource='+key+',msg:\'bind\'"'
    if name=='tx':init='SecAction "id:921000,phase:1,pass,nolog,setvar:tx.bucket=quince"\n'+init
    (p/(name+'.conf')).write_text(base%init)
(p/'cases.txt').write_text('\n'.join(forms)+'\n')
(p/'inputs.tsv').write_text('''quince-write\tPOST\tX-Bucket=quince
fig-read\tGET\tX-Bucket=fig
quince-read\tGET\tX-Bucket=quince
empty-write\tPOST\tX-Bucket=
absent-read\tGET\t-
empty-read\tGET\tX-Bucket=
repeat-qf\tGET\tX-Bucket=quince|X-Bucket=fig
repeat-fq\tGET\tX-Bucket=fig|X-Bucket=quince
mixed-qf\tGET\tx-bucket=quince|X-BUCKET=fig
mixed-fq\tGET\tX-BUCKET=fig|x-bucket=quince
empty-first\tGET\tX-Bucket=|X-Bucket=fig
empty-last\tGET\tX-Bucket=fig|X-Bucket=
''')
