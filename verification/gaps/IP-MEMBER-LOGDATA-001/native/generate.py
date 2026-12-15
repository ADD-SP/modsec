from pathlib import Path
p=Path(__file__).parent/'fixtures'
original=(p/'original.conf').read_text()
for binding in ['unbound','bound']:
 for syntax in ['colon','dot']:
  separator=':' if syntax=='colon' else '.'
  text=original
  if binding=='bound':
   text=text.replace('SecRequestBodyAccess Off\n','SecRequestBodyAccess Off\nSecAction "id:929000,phase:1,pass,nolog,initcol:ip=%{REQUEST_HEADERS:X-Fruit-Binding}"\n')
  # These are explicitly diagnostic variants, not the unchanged original.
  text=text.replace('pass,nolog,logdata:%{IP:melon}',f'pass,log,msg:\'fruit-read\',logdata:\'melon=<%{{IP{separator}melon}}> plum=<%{{IP{separator}plum}}>\'')
  (p/f'{binding}-{syntax}.conf').write_text(text)
 # An appended log rule preserves the original actions (including nolog).
 text=original
 if binding=='bound':
  text=text.replace('SecRequestBodyAccess Off\n','SecRequestBodyAccess Off\nSecAction "id:929000,phase:1,pass,nolog,initcol:ip=%{REQUEST_HEADERS:X-Fruit-Binding}"\n')
 text+='SecRule REQUEST_URI "@streq /read" "id:929004,phase:1,pass,log,msg:\'colon=<%{IP:melon}> dot=<%{IP.melon}>\',logdata:\'colon=<%{IP:melon}> dot=<%{IP.melon}> plum=<%{IP:plum}>\'"\n'
 (p/f'{binding}-appended.conf').write_text(text)
