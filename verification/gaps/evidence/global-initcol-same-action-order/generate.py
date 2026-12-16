from pathlib import Path
p=Path('/tmp/t1585-native')
p.joinpath('inputs.tsv').write_text('fresh\nrepeat\n')
p.joinpath('seed-inputs.tsv').write_text('seed\tX-Guava\tTamarind\nfresh\nrepeat\nempty\tX-Guava\t\nfresh-after-empty\n')
base='SecRuleEngine On\n'
combined='SecAction "id:95800,phase:1,pass,nolog,initcol:global=fruit,setvar:GLOBAL.label=seed"\n'
split='SecAction "id:95800,phase:1,pass,nolog,initcol:global=fruit"\nSecAction "id:95802,phase:1,pass,nolog,setvar:GLOBAL.label=seed"\n'
reader='SecRule GLOBAL:label "@unconditionalMatch" "id:95801,phase:1,pass,log,t:none,msg:\'global-label\',logdata:\'%{MATCHED_VAR}\'"\n'
for name,actions in [('minimal-global-combined',combined),('minimal-global-separate',split),('minimal-global-reversed',combined.replace('initcol:global=fruit,setvar:GLOBAL.label=seed','setvar:GLOBAL.label=seed,initcol:global=fruit'))]:
 p.joinpath(name+'.conf').write_text(base+actions+reader)
# Every augmented reader has direct presence, cardinality, delimited value, and repeated phase1/3 observations.
def readers(start,phase=1):
 return f'''SecRule &GLOBAL:label "@eq 0" "id:{start},phase:{phase},pass,log,t:none,msg:'absent'"
SecRule &GLOBAL:label "@eq 1" "id:{start+1},phase:{phase},pass,log,t:none,msg:'present'"
SecRule GLOBAL:label "@unconditionalMatch" "id:{start+2},phase:{phase},pass,log,t:none,msg:'value',logdata:'[%{{MATCHED_VAR}}]'"
SecRule GLOBAL:label "@rx ^$" "id:{start+3},phase:{phase},pass,log,t:none,msg:'empty'"
'''
# unbound vs A=pear (previously bound) followed by B=plum (new bucket); read both after the combined action.
for initial in ['unbound','A','B']:
 for order in ['init-set','set-init']:
  for label in ['Guava']:
   name=f'{initial}-{order}-'+('empty' if label=='' else 'fruit')
   s=base
   if initial!='unbound':
    key='pear' if initial=='A' else 'plum'
    s+=f'SecAction "id:96000,phase:1,pass,nolog,initcol:global={key}"\nSecAction "id:96001,phase:1,pass,nolog,setvar:GLOBAL.label=Tamarind"\n'
   s+=readers(96010)
   actions=['initcol:global=plum',f'setvar:GLOBAL.label={label}']
   if order=='set-init': actions.reverse()
   s+='SecAction "id:96020,phase:1,pass,nolog,'+','.join(actions)+'"\n'
   s+=readers(96030)+readers(96040)
   s+='SecAction "id:96050,phase:1,pass,nolog,initcol:global=pear"\n'+readers(96060)
   s+='SecAction "id:96070,phase:1,pass,nolog,initcol:global=plum"\n'+readers(96080)+readers(96090,3)
   p.joinpath('variants',name+'.conf').write_text(s)
for name,actions in [('seeded-combined',combined),('seeded-reversed',combined.replace('initcol:global=fruit,setvar:GLOBAL.label=seed','setvar:GLOBAL.label=seed,initcol:global=fruit')),('seeded-split',split)]:
 s=base+actions+reader+readers(96100)
 s+='SecRule REQUEST_HEADERS:X-Guava "@unconditionalMatch" "id:96110,phase:1,pass,nolog,t:none,setvar:GLOBAL.label=%{MATCHED_VAR}"\n'
 s+=readers(96120)+readers(96130)+readers(96140,3)
 p.joinpath(name+'.conf').write_text(s)
