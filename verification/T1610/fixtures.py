from pathlib import Path
p=Path('/tmp/plum1610/fixtures')
lines=['# verger é 雪','SecWebAppId Plum','SecRuleEngine On','SecRule REQUEST_METHOD "@streq GET" "id:82930,phase:1,pass,log,msg:\'method-known\'"','SecRule WEBAPPID "@streq Plum" "id:82931,phase:1,pass,log,msg:\'exact-Plum\',logdata:\'label=%{WEBAPPID}\'"','SecRule WEBAPPID "@contains Lychee" "id:82932,phase:1,pass,log,msg:\'fruit-miss\'"']
for name,nl in [('lf','\n'),('crlf','\r\n')]:
    child=p/f'{name}.conf'
    child.write_bytes((nl.join(lines)+nl).encode())
    (p/f'{name}-root.conf').write_bytes((f'Include {child}'+nl).encode())
