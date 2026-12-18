from pathlib import Path
import sys
root=Path(sys.argv[1])
root.mkdir(parents=True, exist_ok=True)
for directive in ('Msg','Tag','Id'):
 for selector in ('&ARGS','&ARGS_GET','&ARGS_POST','&ARGS:/^fruit/','&ARGS_GET:fruit','&ARGS_POST:/^fruit/'):
  for variant,operator,extra in [('rx','@rx .',''),('zero','@streq 0',''),('value','@streq pear',''),('number','@ge 2',''),('capture','@rx ^(.*)$',',capture'),('transform','@streq 32',',t:hexEncode'),('macro','@rx ^%{TX.needle}$','')]:
   name=f'{directive}-{selector[1:].replace(":", "_").replace("/", "").replace("^", "")}-{variant}'
   by={'Msg':'Birch','Tag':'\"orchard\"','Id':'879501'}[directive]
   source=f'''SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecAction "id:879500,phase:1,pass,nolog,setvar:tx.needle=2"
SecRule {selector} "{operator}" "id:879501,phase:2,pass,log,msg:'Birch',tag:orchard,logdata:'%{{MATCHED_VAR_NAME}}~%{{MATCHED_VAR}}',setvar:tx.count=+1,setvar:tx.walk='%{{tx.walk}}[%{{MATCHED_VAR_NAME}}~%{{MATCHED_VAR}}]',setvar:tx.last=%{{MATCHED_VAR_NAME}},setvar:tx.snap='%{{TX.0}}~%{{TX.1}}'{extra}"
SecRuleUpdateTargetBy{directive} {by} "ARGS:/^basket/"
SecAction "id:879502,phase:2,pass,log,msg:'readback',logdata:'%{{tx.count}};%{{tx.walk}};%{{tx.last}}'"
'''
   (root/f'{name}.conf').write_text(source)
