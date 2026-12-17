from pathlib import Path
p=Path(__file__).resolve().parent
setup='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
public=setup+'''SecRule ARGS_NAMES "@streq rambutan" "id:224700,phase:1,pass,log,t:none,t:lowercase,msg:rambutan,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.saved=%{MATCHED_VAR_NAME}"
SecRule TX:saved "@streq ARGS_NAMES:RamBuTan" "id:224701,phase:3,pass,log,t:none,msg:rambutan,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'"
SecRule TX:saved "@streq ARGS_NAMES:rambutan" "id:224702,phase:3,pass,log,t:none,msg:rambutan,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'"
'''
(p/'public.conf').write_text(public)
(p/'public.tsv').write_text('public\tPOST\t/orchard?RamBuTan=rose\tFig=amber\nnegative\tPOST\t/orchard?Fig=RamBuTan\tFig=amber\n')
import json
meta={}
for label,mixed,upper,lower in [('matrix','RamBuTan','RAMBUTAN','rambutan'),('altered','LyChEe','LYCHEE','lychee')]:
 rules=[setup]; n=225000 if label=='matrix' else 226000
 def rule(sel,op,phase,more,kind):
  global n
  n+=1;meta[str(n)]={'fixture':label,'selector':sel,'phase':phase,'operator':op,'kind':kind}
  rules.append(f'SecRule {sel} "{op}" "id:{n},phase:{phase},pass,log,t:none,{more},msg:fruit,logdata:\'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}\'"\n')
 # Known-answer method/URI verify processURI argument ordering; intentionally always positive.
 rule('REQUEST_METHOD','@streq POST',1,'t:none','method')
 rule('REQUEST_URI','@beginsWith /orchard',1,'t:none','uri')
 for coll in ['ARGS_NAMES','ARGS_GET_NAMES','ARGS_POST_NAMES']:
  for suffix in ['',':'+mixed,':'+lower]:
   sel=coll+suffix
   for phase in [1,2]:
    for trans,val in [('none',mixed),('lowercase',lower)]:
     key=f'k{n+1}'
     rule(sel,'@streq '+val,phase,f't:{trans},setvar:tx.{key}n=%{{MATCHED_VAR_NAME}},setvar:tx.{key}v=%{{MATCHED_VAR}}',f'{coll}/{"literal" if suffix else "bare"}/{trans}')
     rule('TX:'+key+'n','@beginsWith '+coll+':',3,'t:none','saved-name')
     for spelling in [mixed,upper,lower]:
      rule('TX:'+key+'n','@streq '+coll+':'+spelling,3,'t:none','exact-name-witness')
     rule('TX:'+key+'v','@streq '+val,5,'t:none','saved-value')
 for coll in ['ARGS','ARGS_GET','ARGS_POST']:
  for trans,val in [('none','ROSE'),('lowercase','rose')]:
   key=f'v{n+1}'
   rule(coll,'@streq '+val,2,f't:{trans},setvar:tx.{key}n=%{{MATCHED_VAR_NAME}},setvar:tx.{key}v=%{{MATCHED_VAR}}','argument-value/'+trans)
   rule('TX:'+key+'n','@beginsWith '+coll+':',3,'t:none','value-saved-name')
   rule('TX:'+key+'v','@streq '+val,5,'t:none','value-saved-value')
 (p/f'{label}.conf').write_text(''.join(rules))
 rows=[]
 def row(tag,q,b):rows.append(f'{tag}\tPOST\t/orchard?{q}\t{b}\n')
 row('mixed',mixed+'=ROSE','Fig=amber')
 row('upper-mixed-lower',f'{upper}=ROSE&{mixed}=rose&{lower}=red',f'{lower}=ROSE&{mixed}=rose&{upper}=red')
 row('lower-mixed-upper',f'{lower}=ROSE&{mixed}=rose&{upper}=red',f'{upper}=ROSE&{mixed}=rose&{lower}=red')
 row('mixed-upper',f'{mixed}=ROSE&{upper}=rose',f'{upper}=ROSE&{mixed}=rose')
 row('upper-mixed',f'{upper}=ROSE&{mixed}=rose',f'{mixed}=ROSE&{upper}=rose')
 row('equal',f'{mixed}=ROSE&{mixed}=rose',f'{mixed}=ROSE&{mixed}=rose')
 row('query-only',f'{upper}=ROSE&{mixed}=rose','')
 row('body-only','',f'{upper}=ROSE&{mixed}=rose')
 row('cross-source',f'{upper}=ROSE',f'{mixed}=ROSE')
 row('cross-source-reverse',f'{mixed}=ROSE',f'{upper}=ROSE')
 row('values-only',f'Fig={mixed}',f'Pear={upper}')
 row('fresh-negative','Fig=amber','Pear=gold')
 (p/f'{label}.tsv').write_text(''.join(rows))
(p/'rule-metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
