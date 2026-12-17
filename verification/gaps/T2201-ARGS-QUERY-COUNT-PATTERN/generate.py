from pathlib import Path
p=Path('/tmp/t2201-pair/fixtures');p.mkdir(exist_ok=True)
count='''SecRuleEngine On
SecRule &ARGS_GET:/^hamper_/ "@eq 2" "id:219330,phase:1,pass,log,msg:'count-two',logdata:'%{MATCHED_VAR}'"
SecRule &ARGS_GET:hamper_37 "@eq 2" "id:219331,phase:1,pass,log,msg:'literal-count-two',logdata:'%{MATCHED_VAR}'"
'''
(p/'count.conf').write_text(count)
original=['hamper_37=QUINCE&hamper_82=DAMSON','hamper_37=FIG&hamper_82=DAMSON','other_37=QUINCE','hamper_37=QUINCE&hamper_37=DAMSON','hamper_37=DAMSON&hamper_37=QUINCE','hamper_37=QUINCE&hamper_82=DAMSON']
(p/'original.tsv').write_text(''.join('GET\t/orchard?'+q+'\n' for q in original))
cases=[('repeated','hamper_37=QUINCE&hamper_37=DAMSON'),('distinct','hamper_37=QUINCE&hamper_82=DAMSON'),('missing',''),('single','hamper_37=FIG'),('empty-pair','hamper_37=&hamper_82='),('unrelated','other_37=QUINCE&other_82=DAMSON'),('mixed','hamper_37=FIG&other_82=DAMSON'),('renamed-repeated','crate_09=PEAR&crate_09=APPLE'),('renamed-distinct','crate_09=PEAR&crate_14=APPLE'),('renamed-single','crate_09=PEAR'),('url-key-preparation','hamper%5F37=QUINCE&hamper%5F82=DAMSON'),('repeat-final','hamper_37=QUINCE&hamper_37=DAMSON')]
(p/'controls.tsv').write_text(''.join('GET\t/orchard?'+q+'\n' for label,q in cases)+'GET\t/orchard\n')
(p/'labels.txt').write_text('\n'.join(label for label,q in cases)+'\nno-query\n')
for name,target in [('pattern','&ARGS_GET:/^hamper_/'),('literal','&ARGS_GET:hamper_37'),('whole','&ARGS_GET'),('renamed','&ARGS_GET:/^crate_/')]:
 (p/(name+'.conf')).write_text('''SecRuleEngine On
SecAction "id:220100,phase:1,pass,nolog,setvar:TX.saved=unset"
SecRule '''+target+''' "@ge 0" "id:220101,phase:1,pass,log,msg:'count',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.saved=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}"
SecRule TX:saved "@rx .+" "id:220102,phase:2,pass,log,msg:'later-count',logdata:'%{TX.saved}'"
''')
