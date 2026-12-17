from pathlib import Path
p=Path(__file__).parent/'fixtures'
s=(p/'target_noaddition.conf').read_text().replace('hamper_','crate_').replace('DAMSON','PAPAYA').replace('fruit-label','orchard-label').replace('target-witness','later-orchard').replace('219340','220240').replace('219341','220241').replace('219342','220242')
s=s.replace('setvar:TX.saved=empty','setvar:TX.saved=empty,setvar:TX.name=none')
s=s.replace("msg:'orchard-label',", "msg:'orchard-label',tag:'fruit-control',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.name=%{MATCHED_VAR_NAME},")
s=s.replace("%{TX.hits}|%{TX.saved}'", "%{TX.hits}|%{TX.saved}|%{TX.name}'")
(p/'altered_noaddition.conf').write_text(s)
update='SecRuleUpdateTargetByMsg "orchard-label" "ARGS_GET:supplement"\n'
(p/'altered_addition.conf').write_text(s+update)
(p/'altered_literaladdition.conf').write_text(s.replace('ARGS_GET:/^crate_/','ARGS_GET:crate_37')+update)
queries=['','unrelated=PAPAYA','crate_37=PAPAYA','supplement=PAPAYA','crate_37=PAPAYA&supplement=PAPAYA','supplement=PAPAYA&crate_37=PAPAYA','crate_37=FIG&supplement=FIG','crate_37=PAPAYA']
(p/'altered.tsv').write_text(''.join('GET\t/grove?'+q+'\n' for q in queries))
