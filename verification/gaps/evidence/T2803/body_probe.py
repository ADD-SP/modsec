"""Three inert body-limit mode transitions; no network or file actions."""
from pathlib import Path
import subprocess
root = Path(__file__).parent
for initial,mode in [('On','DetectionOnly'),('DetectionOnly','On'),('On','Off')]:
    rules=f'SecRuleEngine {initial}\nSecRequestBodyAccess On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\nSecAction "id:101,phase:1,pass,ctl:ruleEngine={mode}"\n'
    name='body-'+initial+'-'+mode
    (root/(name+'.conf')).write_text(rules)
    h=lambda s:s.encode().hex()
    data='\n'.join([h('ordinary.conf'),str(len(rules.splitlines())),*map(h,rules.splitlines()),h('GET'),h('/test?test=test'),h('1.1'),h('127.0.0.1'),'12345',h('127.0.0.1'),'80','0',h('pear'),'0',h(''),h('HTTP/1.1')])+'\n'
    (root/(name+'.frame')).write_text(data)
    out=subprocess.run(['/tmp/t2803-native'],input=data,text=True,capture_output=True,check=True)
    (root/(name+'.native')).write_text(out.stdout)

# Preserve a distinct, pre-existing default-action discrepancy without changing it.
rules = 'SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 3\nSecAction "id:101,phase:1,pass,ctl:ruleEngine=On"\n'
(root/'body-default.conf').write_text(rules)
data='\n'.join([h('ordinary.conf'),str(len(rules.splitlines())),*map(h,rules.splitlines()),h('GET'),h('/test?test=test'),h('1.1'),h('127.0.0.1'),'12345',h('127.0.0.1'),'80','0',h('pear'),'0',h(''),h('HTTP/1.1')])+'\n'
(root/'body-default.frame').write_text(data)
(root/'body-default.native').write_text(subprocess.run(['/tmp/t2803-native'],input=data,text=True,capture_output=True,check=True).stdout)
