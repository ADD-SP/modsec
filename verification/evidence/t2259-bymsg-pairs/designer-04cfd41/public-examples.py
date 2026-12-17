from pathlib import Path
import json,re,hashlib
p=Path(__file__).resolve().parent
meta=json.loads((p/'metadata.json').read_text())
body=(p/'public-1078-7800172837.md').read_text()
quoted=re.search(r'```apache\n(.*?)```',body,re.S).group(1).strip()
plain='SecRuleUpdateTargetByMsg KiWi ARGS_GET:basket'
lower='secruleupdatetargetbymsg KiWi "ARGS_GET:basket"'
for d in [plain,lower]: assert f'`{d}`' in body
for name,d in [('public-exact-quoted',quoted),('public-exact-plain',plain),('public-exact-lower',lower)]:
    source='''SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess On
SecAuditEngine Off
SecRule REQUEST_METHOD "@streq GET" "id:82400,phase:1,pass,log,msg:'method-control'"
'''+d+'''\nSecRule ARGS_GET:seed "@streq kumquat" "id:82401,phase:1,pass,log,msg:'KiWi',setvar:TX.hits=+1,setvar:TX.last=%{MATCHED_VAR_NAME},setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR_NAME},logdata:'%{TX.hits}|%{TX.last}|%{TX.trace}'"
'''
    for phase in range(1,6):
        source+=f'''SecRule TX:hits "@ge 1" "id:{82401+phase},phase:{phase},pass,log,msg:'witness-{phase}',logdata:'%{{TX.hits}}|%{{TX.last}}|%{{TX.trace}}'"\n'''
    (p/'fixtures'/f'{name}.conf').write_text(source)
    (p/'fixtures'/f'{name}.tsv').write_text(''.join(f'{n}\tGET\t{u}\n' for n,u in [
      ('added','/grove?seed=fig&basket=kumquat'),('miss','/grove?seed=fig&basket=melon'),
      ('both','/grove?seed=kumquat&basket=kumquat'),('reverse','/grove?basket=kumquat&seed=kumquat'),
      ('original','/grove?seed=kumquat&basket=fig'),('fresh','/grove?seed=fig&basket=fig')]))
    meta[name]={'label':'KiWi','key':'basket','added':True,'directive':d,'public':True}
(p/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
(p/'public-extraction.json').write_text(json.dumps({'comment':7800172837,'pr':1078,'fenced_sha256':hashlib.sha256((quoted+'\n').encode()).hexdigest(),'inline_exact':[plain,lower],'exact_uris':['/grove?seed=fig&basket=kumquat','/grove?seed=fig&basket=melon'],'limitations':'Full original rules/clients/transactions not published in comment. Reconstructed missing witness labels, rule order, trace storage and unspecified negative URI values. Published explicit directive bytes, operator kumquat, IDs 82400-82406 and documented positive/negative/control observations retained. No historical full-file hash or inode continuity claim.'},indent=2)+'\n')
