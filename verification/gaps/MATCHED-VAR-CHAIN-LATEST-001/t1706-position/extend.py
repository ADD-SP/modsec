from pathlib import Path
root=Path(__file__).resolve().parent
# Fixed labels distinguish each link, never expanded macros in messages/data.
for p in (root/'rules').glob('*.conf'):
 lines=p.read_text().splitlines()
 links=[i for i,line in enumerate(lines) if line.startswith('SecRule ARGS:') and 'id:150' not in line]
 if len(links)>1:
  for position,i in enumerate(links[1:],1):
   label=['apple','pear','grape'][position]
   # Actions begin after the operator's closing double quote.
   prefix,actions=lines[i].rsplit(' "',1)
   lines[i]=prefix+' "'+f"msg:'{label}',logdata:'{label}-data',"+actions
 p.write_text('\n'.join(lines)+'\n')
for name in ('later_matched','later_failed'):
 original=(root/'rules'/f'{name}.conf').read_text()
 for suffix,rhs in [('literal','pear'),('name','%{MATCHED_VAR_NAME}')]:
  text=original.replace('ARGS:later "@streq %{MATCHED_VAR}"','ARGS:later "@streq '+rhs+'"')
  (root/'rules'/f'{name}_{suffix}.conf').write_text(text)
inputs=(root/'inputs.txt').read_text().splitlines()
inputs.insert(-1,'/fruit?a=ApPlE&b=PeAr&c=pear&n=ARGS:b&later=&empty=')
(root/'inputs.txt').write_text('\n'.join(inputs)+'\n')
(root/'cases.txt').write_text('\n'.join(p.stem for p in sorted((root/'rules').glob('*.conf')))+'\n')
