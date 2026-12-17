from pathlib import Path
import json,hashlib
p=Path(__file__).resolve().parent
(p/'fixtures').mkdir(exist_ok=True)
body=next(x['body'] for x in json.loads((p/'public-discussion.json').read_text())['items'] if x['id']==7802410229)
public="SECRULEUPDATETARGETBYMSG 'LoQuAt' 'ARGS_GET:crate'"
assert public in body
(p/'public-origin.txt').write_text('PR1091 comment7802410229 full body SHA256 '+hashlib.sha256(body.encode()).hexdigest()+'\nExact line: '+public+'\nThe public comment specifies this directive, not full historical fixture bytes. Surrounding rules below are explicit reconstruction; no historical fixture byte identity asserted.\n')
variants={
'public-single':(public,'LoQuAt','crate'),
'public-single-selector-bare':("SECRULEUPDATETARGETBYMSG 'LoQuAt' ARGS_GET:crate",'LoQuAt','crate'),
'public-double':('secruleupdatetargetbymsg "LoQuAt" "ARGS_GET:crate"','LoQuAt','crate'),
'public-bare':('SecRuleUpdateTargetByMsg LoQuAt ARGS_GET:crate','LoQuAt','crate'),
'altered-single':("SecRuleUpdateTargetByMsg 'PeAcH' 'ARGS_GET:hamper'",'PeAcH','hamper'),
'altered-bare':("sEcRuLeUpDaTeTaRgEtByMsG 'PeAcH' ARGS_GET:hamper",'PeAcH','hamper'),
'altered-double':('SecRuleUpdateTargetByMsg "PeAcH" "ARGS_GET:hamper"','PeAcH','hamper'),
'selector-case-miss':('SecRuleUpdateTargetByMsg peach ARGS_GET:hamper','PeAcH','hamper'),
'older-spaces':('SecRuleUpdateTargetByMsg \'fruit label\' "ARGS_GET:basket"','fruit label','basket'),
'missing':('SecRuleUpdateTargetByMsg LoQuAt','LoQuAt','crate'),
'extra':('SecRuleUpdateTargetByMsg LoQuAt ARGS_GET:crate surplus','LoQuAt','crate'),
}
for name,(update,msg,key) in variants.items():
 text=f"""SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:87300,phase:1,pass,log,msg:'method-control'"
SecAction "id:87301,phase:1,pass,nolog,setvar:TX.hits=0"
SecRule ARGS_GET:twig "@streq apricot" "id:87302,phase:1,pass,log,msg:'{msg}',setvar:TX.hits=+1,logdata:'%{{MATCHED_VAR_NAME}}',tag:'orchard'"
SecRule TX:hits "@gt 0" "id:87303,phase:2,pass,log,msg:'later-witness',logdata:'%{{TX.hits}}'"
{update}
"""
 (p/'fixtures'/f'{name}.conf').write_text(text)
 rows=[('added-hit',f'/orchard?twig=plum&{key}=apricot'),('added-miss',f'/orchard?twig=plum&{key}=guava'),('original-hit','/orchard?twig=apricot'),('both-hit',f'/orchard?twig=apricot&{key}=apricot'),('fresh-miss',f'/orchard?{key}=guava')]
 (p/'fixtures'/f'{name}.tsv').write_text(''.join(a+'\t'+b+'\n' for a,b in rows))
