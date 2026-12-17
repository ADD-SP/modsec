from pathlib import Path
import hashlib
p=Path(__file__).parent
p.joinpath('fixtures').mkdir(exist_ok=True)
# Exact publicly printed three directive lines, with one explicitly added engine setting.
exact='''SecRuleUpdateTargetByMsg LoQuAt ARGS_GET:crate
SecRule ARGS_GET:twig "@streq apricot" "id:86230,phase:1,pass,log,msg:'LoQuAt',setvar:TX.name=%{MATCHED_VAR_NAME},logdata:'%{MATCHED_VAR_NAME}'"
SecRule TX:name "@streq ARGS_GET:CRATE" "id:86231,phase:1,pass,log,msg:'uppercase-member'"
'''
public=p.joinpath('public-comment.txt').read_text()
assert all(line in public for line in exact.splitlines())
p.joinpath('public-lines.txt').write_text(exact)
p.joinpath('fixtures/case-reduction.conf').write_text('SecRuleEngine On\n'+exact)
common='''SecRuleEngine On
SecAction "id:87300,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.last=empty,setvar:TX.trace=empty"
SecRule REQUEST_METHOD "@streq GET" "id:87301,phase:1,pass,log,msg:'method-control'"
SecRule ARGS_GET:stem "@rx ^(apricot|quince)$" "id:87302,phase:1,pass,log,msg:'CuRaNt',tag:'orchard',setvar:TX.hits=+1,setvar:TX.last=%{MATCHED_VAR_NAME},setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR_NAME},logdata:'%{TX.hits}|%{TX.last}|%{TX.trace}|%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'"
SecRule TX:hits "@rx ^[1-9]" "id:87303,phase:1,pass,log,msg:'later-tx',logdata:'%{TX.hits}|%{TX.last}|%{TX.trace}'"
SecRule TX:last "@streq ARGS_GET:CrAtE" "id:87304,phase:2,pass,log,msg:'mixed-member',logdata:'%{TX.last}'"
SecRule TX:hits "@streq 2" "id:87305,phase:2,pass,log,msg:'two-actions',logdata:'%{TX.hits}|%{TX.trace}'"
'''
for name,directive in [('bare','SecRuleUpdateTargetByMsg CuRaNt ARGS_GET:crate'),('quoted','secruleupdatetargetbymsg "CuRaNt" "args_get:CRATE"'),('msg-miss','SecRuleUpdateTargetByMsg curant ARGS_GET:crate'),('tag-control','SecRuleUpdateTargetByTag "orchard" "ARGS_GET:CRATE"')]:
 p.joinpath('fixtures/'+name+'.conf').write_text(common+directive+'\n')
p.joinpath('fixtures/cases.tsv').write_text('''public-upper\t/orchard?CRATE=apricot
lower\t/orchard?crate=apricot
miss\t/orchard?crate=guava
mixed\t/orchard?CrAtE=apricot
original\t/orchard?stem=apricot
both\t/orchard?stem=apricot&CrAtE=apricot
reversed\t/orchard?CrAtE=apricot&stem=apricot
duplicate\t/orchard?CrAtE=apricot&CrAtE=quince
plural\t/orchard?stem=apricot&stem=quince&crate=apricot
fresh\t/orchard?CrAtE=plum
''')
with p.joinpath('input-hashes.txt').open('w') as out:
 for f in sorted(p.joinpath('fixtures').glob('*')):
  st=f.stat();out.write(f'{hashlib.sha256(f.read_bytes()).hexdigest()} {f.name} size={st.st_size} device={st.st_dev} inode={st.st_ino}\n')
