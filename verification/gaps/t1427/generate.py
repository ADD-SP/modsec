from pathlib import Path
p=Path('/tmp/t1427')
for name,body in [('fig',b'{"peach":"fig"}'),('pear',b'{"peach":"pear"}'),('grape',b'{"peach":"grape"}'),('berry',b'{"berry":"fig"}')]:
 (p/(name+'.json')).write_bytes(body)
(p/'cases.tsv').write_text('fig\tfig.json\npear\tpear.json\ngrape\tgrape.json\nfresh_fig\tfig.json\nberry\tberry.json\n')
base='''SecRuleEngine On
SecRequestBodyAccess On
SecRequestBodyLimit 1024
SecRequestBodyNoFilesLimit 16
SecRequestBodyLimitAction Reject
SecResponseBodyAccess Off
SecAuditEngine Off
SecRule REQUEST_HEADERS:Content-Type "@streq application/json" "id:1427000,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"
'''
id=1427000
lines=[base]
def rule(var,op,phase,label,extra=''):
 global id
 id+=1
 return f'SecRule {var} "{op}" "id:{id},phase:{phase},pass,log,msg:\'{label}\'{extra}"\n'
for phase in [1,2,5]:
 lines.append(rule('REQUEST_METHOD','@streq POST',phase,f'p{phase}-snapshot',",logdata:'body=[%{REQBODY_ERROR}];processor=[%{REQBODY_PROCESSOR_ERROR}];selected=[%{REQBODY_PROCESSOR}];diagnostic=[%{REQBODY_ERROR_MSG}]'"))
 for var in ['REQBODY_ERROR','REQBODY_PROCESSOR_ERROR']:
  for val,label in [('0','zero'),('1','one'),('','empty')]:
   lines.append(rule(var,'@streq '+(val or '%{TX.t1427_absent}'),phase,f'p{phase}-{var}-{label}',",logdata:'value=[%{MATCHED_VAR}]'"))
  for count in [0,1]:
   lines.append(rule('&'+var,f'@eq {count}',phase,f'p{phase}-{var}-count{count}'))
(p/'original.conf').write_text(''.join(lines))
# Minimal lifecycle/fixture unchanged, only phase-1 body-error probes remain.
(p/'minimal.conf').write_text(base+rule('REQUEST_METHOD','@streq POST',1,'retained',",logdata:'body=[%{REQBODY_ERROR}]'")+''.join(rule('REQBODY_ERROR','@streq '+(v or '%{TX.t1427_absent}'),1,'direct-'+label) for v,label in [('0','zero'),('1','one'),('','empty')]))
