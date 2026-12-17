from pathlib import Path
import hashlib,re,json
root=Path(__file__).resolve().parent
public=(root/'public-1078-7800172837.md').read_text()
fence=re.search(r'```apache\n(.*?)```',public,re.S).group(1)
assert fence == 'SecRuleUpdateTargetByMsg KiWi "ARGS_GET:basket"\n'
variants={
'public-quoted':(fence.strip(),'KiWi','basket',True),
'public-plain':('SecRuleUpdateTargetByMsg KiWi ARGS_GET:basket','KiWi','basket',True),
'public-lower-keyword':('secruleupdatetargetbymsg KiWi "ARGS_GET:basket"','KiWi','basket',True),
'plain':('SecRuleUpdateTargetByMsg BeRrY ARGS_GET:tray','BeRrY','tray',True),
'lower-plain':('secruleupdatetargetbymsg BeRrY ARGS_GET:tray','BeRrY','tray',True),
'mixed-plain':('sEcRuLeUpDaTeTaRgEtByMsG BeRrY ARGS_GET:tray','BeRrY','tray',True),
'upper-single':("SECRULEUPDATETARGETBYMSG 'BeRrY' 'ARGS_GET:tray'",'BeRrY','tray',True),
'quoted-both':('SecRuleUpdateTargetByMsg "BeRrY" "ARGS_GET:tray"','BeRrY','tray',True),
'single-msg-plain':("SecRuleUpdateTargetByMsg 'BeRrY' ARGS_GET:tray",'BeRrY','tray',True),
'message-case-miss':('SecRuleUpdateTargetByMsg berry ARGS_GET:tray','BeRrY','tray',False),
'message-case-miss-quoted':('SecRuleUpdateTargetByMsg "berry" "ARGS_GET:tray"','BeRrY','tray',False),
'key-case-miss':('SecRuleUpdateTargetByMsg BeRrY ARGS_GET:TRAY','BeRrY','tray',True),
'collection-lower':('SecRuleUpdateTargetByMsg BeRrY args_get:tray','BeRrY','tray',True),
'no-update':('', 'BeRrY','tray',False),
'missing-target':('SecRuleUpdateTargetByMsg BeRrY','BeRrY','tray',None),
'missing-message':('SecRuleUpdateTargetByMsg','BeRrY','tray',None),
'missing-target-lower':('secruleupdatetargetbymsg BeRrY','BeRrY','tray',None),
'unknown-target':('SecRuleUpdateTargetByMsg BeRrY FRUIT_UNKNOWN:tray','BeRrY','tray',None),
'extra-operand':('SecRuleUpdateTargetByMsg BeRrY ARGS_GET:tray plum','BeRrY','tray',None),
}
metadata={}
for name,(directive,label,key,added) in variants.items():
    s='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
    s+='SecRule REQUEST_METHOD "@streq GET" "id:83500,phase:1,pass,log,msg:\'method-control\'"\n'
    s+='SecAction "id:83501,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.last=none,setvar:TX.trace=empty"\n'
    if directive: s+=directive+'\n'
    s+=f'''SecRule ARGS_GET:seed "@streq apricot" "id:83502,phase:1,pass,log,msg:'{label}',setvar:TX.hits=+1,setvar:TX.last=%{{MATCHED_VAR_NAME}},setvar:TX.trace=%{{TX.trace}}/%{{MATCHED_VAR_NAME}},logdata:'%{{TX.hits}}|%{{TX.last}}|%{{TX.trace}}'"
SecRule TX:hits "@ge 0" "id:83503,phase:1,pass,log,msg:'header-witness',logdata:'%{{TX.hits}}|%{{TX.last}}|%{{TX.trace}}'"
SecRule TX:hits "@ge 0" "id:83504,phase:2,pass,log,msg:'body-witness',logdata:'%{{TX.hits}}|%{{TX.last}}|%{{TX.trace}}'"
'''
    (root/'fixtures'/f'{name}.conf').write_text(s)
    (root/'fixtures'/f'{name}.tsv').write_text(''.join(f'{i}\tGET\t{uri}\n' for i,uri in [
        ('added',f'/orchard?seed=fig&{key}=apricot'),('miss',f'/orchard?seed=fig&{key}=melon'),
        ('both',f'/orchard?seed=apricot&{key}=apricot'),('reverse',f'/orchard?{key}=apricot&seed=apricot'),
        ('original',f'/orchard?seed=apricot&{key}=fig'),('fresh',f'/orchard?seed=fig&{key}=fig')]))
    metadata[name]={'label':label,'key':key,'added':added,'directive':directive}
(root/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
(root/'public-fence.sha256').write_text(hashlib.sha256(fence.encode()).hexdigest()+'  exact-public-fence\n')
