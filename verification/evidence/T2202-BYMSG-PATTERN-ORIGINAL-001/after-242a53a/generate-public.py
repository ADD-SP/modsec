from pathlib import Path
p=Path('/tmp/t2202-pair/fixtures')
# #938 ByMsg: ordinary non-chain rule, original pattern and added literal member.
target='''SecRuleEngine On
SecAction "id:219340,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=empty"
SecRule ARGS_GET:/^hamper_/ "@streq DAMSON" "id:219341,phase:1,pass,log,msg:'fruit-label',setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR}"
SecRule TX:saved "@rx .+" "id:219342,phase:2,pass,log,msg:'target-witness',logdata:'%{TX.hits}|%{TX.saved}'"
'''
(p/'target_noaddition.conf').write_text(target)
(p/'target_addition.conf').write_text(target+'SecRuleUpdateTargetByMsg "fruit-label" "ARGS_GET:extra"\n')
(p/'target_literaladdition.conf').write_text(target.replace('ARGS_GET:/^hamper_/','ARGS_GET:hamper_37')+'SecRuleUpdateTargetByMsg "fruit-label" "ARGS_GET:extra"\n')
(p/'target.tsv').write_text(''.join('GET\t/orchard?'+q+'\n' for q in ['hamper_37=DAMSON','extra=DAMSON','hamper_37=FIG&extra=FIG','hamper_37=DAMSON&extra=DAMSON','unrelated=DAMSON','extra=DAMSON']))
