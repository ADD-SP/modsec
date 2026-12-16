from pathlib import Path
p=Path(__file__).parent/'fixtures'
def put(n,lines): (p/(n+'.conf')).write_text('SecRuleEngine On\n'+'\n'.join(lines)+'\n')
def rule(a,id=981750,action=False):
 return ('SecAction ' if action else 'SecRule REQUEST_METHOD "@streq PATCH" ')+f'"id:{id},phase:1,pass,{a}"'
witness=[rule("log,msg:copy,logdata:'copy=[%{TX.copy}]'",981752), 'SecRule &TX:copy "@eq 1" "id:981753,phase:1,pass,log,msg:present"', 'SecRule TX:copy "@streq feijoa" "id:981754,phase:1,pass,log,msg:literal-copy"',rule('log,msg:tail',981755)]
for sep in [':','.']:
 for family,member in [('RULE','msg'),('rule','msg'),('RULE','MSG'),('rule','MSG')]:
  selector=family+sep+member
  for kind in ['retained','assignment','both','action']:
   for decl,msg,init in [('literal','msg:feijoa,',[]),('template',"msg:'fruit-%{TX.fruit}',",[rule('nolog,setvar:TX.fruit=pear',981749)]),('empty',"msg:'%{TX.fruit}',",[rule("nolog,setvar:TX.fruit=%{RULE:unknown}",981749)]),('missing',"msg:'%{TX.fruit}',",[]),('absent','',[])]:
    a=msg
    if kind in ['assignment','both','action']: a+=f'setvar:TX.copy=%{{{selector}}},'
    a+= 'nolog' if kind in ['assignment','action'] else f"log,logdata:'self=%{{{selector}}};copy=[%{{TX.copy}}]'"
    put(f'{family}-{member}-{ord(sep)}-{kind}-{decl}',init+[rule(a,981751 if kind=='assignment' else 981750,kind=='action')]+witness)
# Exact originals, no witnesses added to retained reproduction.
put('original-retained',[rule("log,msg:feijoa,logdata:'self=%{RULE.msg}'")])
put('original-assignment',[rule('nolog,msg:feijoa,setvar:TX.copy=%{RULE.msg}',981751),rule("log,msg:copy,logdata:'copy=[%{TX.copy}]'",981752)])
# logdata assignment uses same changed branch; no self recursive data template.
for sep in [':','.']:
 for decl in ['literal','template','empty','missing','absent']:
  init=[rule('nolog,setvar:TX.fruit=pear',981749)] if decl=='template' else ([rule('nolog,setvar:TX.fruit=%{RULE:unknown}',981749)] if decl=='empty' else [])
  data={'literal':'logdata:pear,','template':"logdata:'fruit-%{TX.fruit}',",'empty':"logdata:'%{TX.fruit}',",'missing':"logdata:'%{TX.fruit}',",'absent':''}[decl]
  put('logdata-'+str(ord(sep))+'-'+decl,init+[rule(f'nolog,msg:feijoa,{data}setvar:TX.copy=%{{RULE{sep}logdata}}',981751)]+witness)
for sel in ['RULE.unknown','RULE:unknown','REQUEST_BASENMAE','RULE.msg','RULE:msg','RULE.id','RULE:id','REQUEST_METHOD']:
 put('control-'+sel.replace(':','colon').replace('.','dot'),[rule(f"log,msg:feijoa,logdata:'self=%{{{sel}}}'")])
put('malformed',[rule("log,msg:feijoa,logdata:'self=%{RULE.msg'")])
put('unknown-action',[rule('log,msg:feijoa,orchard_unknown')])
put('unknown-directive',['OrchardUnknown pear'])
put('literal-logdata',[rule('log,msg:feijoa,logdata:pear')])
put('uri-method-check',['SecRule REQUEST_URI "@streq /orchard" "id:981756,phase:1,pass,log,msg:uri"',rule('log,msg:method')])
