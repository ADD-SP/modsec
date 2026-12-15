from pathlib import Path
p=Path(__file__).parent
cases={
"seconds":"setvar:ip.apple=banana,setvar:ip.pear=cherry,expirevar:ip.apple=2",
"reverse":"expirevar:ip.apple=2,setvar:ip.apple=banana,setvar:ip.pear=cherry",
"missing":"setvar:ip.pear=cherry,expirevar:ip.apple=2",
"overwrite":"setvar:ip.apple=banana,expirevar:ip.apple=2,setvar:ip.apple=orange,setvar:ip.pear=cherry",
"reset":"setvar:ip.apple=banana,expirevar:ip.apple=0,expirevar:ip.apple=2,setvar:ip.pear=cherry",
"zero":"setvar:ip.apple=banana,expirevar:ip.apple=0,setvar:ip.pear=cherry",
"negative":"setvar:ip.apple=banana,expirevar:ip.apple=-1,setvar:ip.pear=cherry",
"text":"setvar:ip.apple=banana,expirevar:ip.apple=orange,setvar:ip.pear=cherry",
"decimal":"setvar:ip.apple=banana,expirevar:ip.apple=1.5,setvar:ip.pear=cherry",
"empty":"setvar:ip.apple=banana,expirevar:ip.apple=,setvar:ip.pear=cherry",
"omitted":"setvar:ip.apple=banana,expirevar:ip.apple,setvar:ip.pear=cherry",
"uppercase":"setvar:ip.apple=banana,expirevar:IP.apple=2,setvar:ip.pear=cherry",
"nodot":"setvar:ip.apple=banana,expirevar:apple=2,setvar:ip.pear=cherry",
}
for name,actions in cases.items():
 text='''SecRuleEngine On
SecAuditEngine Off
SecAction "id:1101,phase:1,pass,nolog,initcol:ip=%{REQUEST_HEADERS:X-Fruit}"
SecRule REQUEST_URI "@streq /write" "id:1102,phase:1,pass,nolog,'''+actions+'''"
SecAction "id:1103,phase:1,pass,log,msg:'fruit snapshot',logdata:'apple=%{IP.apple};pear=%{IP.pear}'"
SecRule &IP:apple "@eq 0" "id:1104,phase:1,pass,log,msg:'apple absent'"
SecRule &IP:pear "@eq 0" "id:1105,phase:1,pass,log,msg:'pear absent'"
'''
 (p/(name+'.conf')).write_text(text)
