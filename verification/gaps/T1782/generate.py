from pathlib import Path
p=Path(__file__).parent/'configs'
spells=['RULE.logdata','rule.logdata','RuLe.logdata','RULE.LOGDATA','RULE.LogData','RULE:logdata','rule:logdata','RuLe:logdata','RULE:LOGDATA','RULE:LogData','RULE.unknown','OTHER.logdata','TX.fruit','RULE.msg','RULE.MSG','rule.msg']
for i,s in enumerate(spells):
 for form in ['action','match','miss']:
  for data in ['literal','present','empty','missing','omitted']:
   lines=['SecRuleEngine On','SecRequestBodyAccess On','SecResponseBodyAccess On']
   if data=='present':lines.append('SecAction "id:9100,phase:1,pass,nolog,setvar:TX.fruit=apple"')
   if data=='empty':lines.append("SecAction \"id:9100,phase:1,pass,nolog,setvar:'TX.fruit=%{TX.absent}'\"")
   label="logdata:'plum'" if data=='literal' else "logdata:'%{TX.fruit}'"
   actions=f"id:9101,phase:1,pass,log,msg:'peach',setvar:'TX.copy=%{{{s}}}'"
   if data!='omitted':actions+=','+label
   prefix='SecAction' if form=='action' else 'SecRule REQUEST_URI "@streq /apple"' if form=='match' else 'SecRule REQUEST_URI "@streq /banana"'
   lines.append(prefix+' "'+actions+'"')
   lines.append('SecRule &TX:fruit "@eq 1" "id:9106,phase:2,pass,log,msg:\'fruit-present\',logdata:\'fruit=<%{TX.fruit}>\'"')
   lines.append('SecRule &TX:fruit "@eq 0" "id:9107,phase:2,pass,log,msg:\'fruit-missing\'"')
   lines += ['SecRule &TX:copy "@eq 1" "id:9102,phase:2,pass,log,msg:\'copy-present\',logdata:\'copy=<%{TX.copy}>\'"', 'SecRule &TX:copy "@eq 0" "id:9103,phase:2,pass,log,msg:\'copy-missing\'"', 'SecRule TX:copy "@rx ^$" "id:9104,phase:2,pass,log,msg:\'copy-empty\'"', 'SecRule &TX:copy "@eq 1" "id:9105,phase:3,pass,log,msg:\'later-copy-present\',logdata:\'copy=<%{TX.copy}>\'"']
   (p/f'{i:02}-{form}-{data}.conf').write_text('\n'.join(lines)+'\n')

# Paired action ordering: preserve originals and prepend logdata to setvar.
for f in list(p.glob('*.conf')):
 if '-data-first' in f.stem:continue
 text=f.read_text()
 lines=text.splitlines()
 for n,line in enumerate(lines):
  if 'id:9101,' in line and ',logdata:' in line:
   before,ld=line.rsplit(',logdata:',1)
   # terminal double quote belongs to full action string
   prefix,sv=before.split(",setvar:",1)
   lines[n]=prefix+",logdata:"+ld[:-1]+",setvar:"+sv+'"'
 (p/(f.stem+'-data-first.conf')).write_text('\n'.join(lines)+'\n')
