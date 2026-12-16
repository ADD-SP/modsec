from pathlib import Path
p=Path(__file__).parent
rules='''SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/saffron
SecRule REQUEST_METHOD "@streq GET" "id:979001,phase:1,pass,log,msg:'method',logdata:'%{MATCHED_VAR}'"
SecRule REQUEST_URI "@streq /palette" "id:979002,phase:1,pass,log,msg:'uri',logdata:'%{MATCHED_VAR}'"
SecAction "id:979300,phase:3,pass,log,msg:'p3',logdata:'scalar=[%{RESPONSE_CONTENT_TYPE}]',setvar:'tx.palette=%{RESPONSE_CONTENT_TYPE}'"
SecRule RESPONSE_HEADERS:Content-Type "@rx .*" "id:979310,phase:3,pass,log,msg:'list-first-match',logdata:'%{MATCHED_VAR}'"
SecAction "id:979400,phase:4,pass,log,msg:'p4',logdata:'scalar=[%{RESPONSE_CONTENT_TYPE}]|body=[%{RESPONSE_BODY}]',setvar:'tx.stage=kiwi'"
SecRule RESPONSE_BODY "@rx .+" "id:979420,phase:4,pass,log,msg:'body',logdata:'%{MATCHED_VAR}',setvar:'tx.fruit=%{MATCHED_VAR}'"
SecAction "id:979500,phase:5,pass,log,msg:'p5',logdata:'scalar=[%{RESPONSE_CONTENT_TYPE}]|body=[%{RESPONSE_BODY}]|palette=[%{TX.palette}]|stage=[%{TX.stage}]|fruit=[%{TX.fruit}]'"
'''
p.joinpath('shared.conf').write_text(rules)
cases=[('saffron',[('Content-Type','text/saffron; dye=gold')]),('indigo',[('Content-Type','text/indigo; dye=blue')]),('space',[('Content-Type',' text/saffron ; dye=gold')]),('tab',[('Content-Type','\ttext/saffron\t; dye=gold')]),('trailing-space',[('Content-Type','text/saffron ; dye=gold')]),('violet-saffron',[('Content-Type','application/x-violet'),('content-type','text/saffron')]),('saffron-violet',[('CONTENT-TYPE','text/saffron'),('Content-Type','application/x-violet')]),('saffron-empty',[('Content-Type','text/saffron'),('content-type','')]),('empty-saffron',[('content-type',''),('CONTENT-TYPE','text/saffron')]),('saffron-indigo',[('Content-Type','text/saffron'),('content-type','text/indigo')]),('indigo-saffron',[('CONTENT-TYPE','text/indigo'),('Content-Type','text/saffron')]),('present-empty',[('Content-Type','')]),('omitted',[]),('semicolon',[('Content-Type','; dye=gold')]),('mixed',[('cOnTeNt-TyPe','text/saffron; dye=gold')]),('upper-value',[('content-type','TEXT/SAFFRON; dye=gold')]),('fresh-omitted',[]),('fresh-positive',[('content-type','text/saffron')])]
with p.joinpath('inputs.tsv').open('w') as f:
 for label,headers in cases:
  for fruit in ['marigold','pear','cherry']:
   fields=[label+'-'+fruit,fruit.encode().hex()]+[k.encode().hex()+'='+v.encode().hex() for k,v in headers]
   f.write('\t'.join(fields)+'\n')
