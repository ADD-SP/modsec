from pathlib import Path
import re,hashlib,json
p=Path(__file__).resolve().parent
body=(p/'public-comment.md').read_text()
blocks=re.findall(r'```apache\n(.*?)```',body,re.S)
assert len(blocks)==3
(p/'public-origin.json').write_text(json.dumps({'comment':7806135083,'body_sha256':hashlib.sha256(body.encode()).hexdigest(),'apache_blocks':blocks,'limitations':'Full fixture, initial comment, Include child and input file historical bytes were not supplied. Exact fenced blocks retained; explicitly reconstructed surroundings, using described headers/inputs. Not historical byte identity.'},indent=2))
f=p/'fixtures';f.mkdir(exist_ok=True)
base=blocks[0]
# Public text says initial comment and directive line 7.
base='# reconstructed initial comment\n'+base
update=base.splitlines()[-1]
variants={
'public-bare':base,
'public-single-target':base.replace(update,"SecRuleUpdateTargetByMsg DaMsOn 'ARGS_GET:hamper'"),
'public-double-target':base.replace(update,'SecRuleUpdateTargetByMsg DaMsOn "ARGS_GET:hamper"'),
'public-single-token':base.replace(update,"sEcRuLeUpDaTeTaRgEtByMsG 'DaMsOn' ARGS_GET:hamper"),
'public-multi-single':base.replace("msg:'DaMsOn'","msg:'golden damson'").replace(update,blocks[1].strip()),
'public-multi-double':base.replace("msg:'DaMsOn'","msg:'golden damson'").replace(update,'SecRuleUpdateTargetByMsg "golden damson" ARGS_GET:hamper'),
'public-empty':base.replace(update,blocks[2].strip()),
'empty-label-single':base.replace("msg:'DaMsOn'","msg:''").replace(update,blocks[2].strip()),
'absent-label-single':base.replace(",msg:'DaMsOn'","").replace(update,blocks[2].strip()),
'empty-label-double':base.replace("msg:'DaMsOn'","msg:''").replace(update,'SecRuleUpdateTargetByMsg "" ARGS_GET:hamper'),
'absent-label-double':base.replace(",msg:'DaMsOn'","").replace(update,'SecRuleUpdateTargetByMsg "" ARGS_GET:hamper'),
'empty-label-no-update':base.replace("msg:'DaMsOn'","msg:''").replace(update,'# no update'),
'absent-label-no-update':base.replace(",msg:'DaMsOn'","").replace(update,'# no update'),
'selector-case-miss':base.replace(update,'SecRuleUpdateTargetByMsg damson ARGS_GET:hamper'),
'literal-hit':base.replace('DaMsOn','DaMsOn.*'),
'literal-near-miss':base.replace("msg:'DaMsOn'","msg:'DaMsOn.*'"),
'missing-target':base.replace(update,'SecRuleUpdateTargetByMsg DaMsOn'),
'extra-operand':base.replace(update,update+' quince'),
'unterminated-double':base.replace(update,'SecRuleUpdateTargetByMsg "DaMsOn ARGS_GET:hamper'),
'unsupported-target':base.replace(update,'SecRuleUpdateTargetByMsg DaMsOn FRUIT_UNKNOWN:hamper'),
'altered-single':base.replace("msg:'DaMsOn'","msg:'QuInCe'").replace(update,"SECRULEUPDATETARGETBYMSG 'QuInCe' ARGS_GET:hamper"),
'altered-multi-single':base.replace("msg:'DaMsOn'","msg:'silver quince'").replace(update,"SecRuleUpdateTargetByMsg 'silver quince' ARGS_GET:hamper"),
'altered-multi-double':base.replace("msg:'DaMsOn'","msg:'silver quince'").replace(update,'SecRuleUpdateTargetByMsg "silver quince" ARGS_GET:hamper'),
'single-tab':base.replace("msg:'DaMsOn'","msg:'golden\tdamson'").replace(update,"SecRuleUpdateTargetByMsg 'golden\tdamson' ARGS_GET:hamper"),
'padding':base.replace(update,"SecRuleUpdateTargetByMsg\t'DaMsOn'\tARGS_GET:hamper"),
}
for name,text in variants.items():(f/(name+'.conf')).write_text(text)
(f/'included-invalid.conf').write_text("# reconstructed included child\n# child line 2\nSecRuleUpdateTargetByMsg DaMsOn 'ARGS_GET:hamper'\n")
(f/'include-invalid.conf').write_text(base.replace(update,'Include '+str(f/'included-invalid.conf')))
(p/'inputs.tsv').write_text('added-hit\t/orchard?hamper=damson\nadded-miss\t/orchard?hamper=plum\nadded-hit-again\t/orchard?hamper=damson\nwrong-key\t/orchard?crate=damson\n')
# A separate input exercises original header match to distinguish an inert empty selector.
(p/'physical-inputs.json').write_text(json.dumps({str(x):{'sha256':hashlib.sha256(x.read_bytes()).hexdigest(),'size':x.stat().st_size,'device':x.stat().st_dev,'inode':x.stat().st_ino} for x in sorted(f.glob('*.conf'))+[p/'inputs.tsv']},indent=2))
