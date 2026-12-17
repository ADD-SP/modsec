from pathlib import Path
import re,json
p=Path('/tmp/t2122-evidence'); b=(p/'public-7793216063.md').read_text()
def block(name): return re.search(r'<summary>'+re.escape(name)+r'</summary>\s*```[^\n]*\n(.*?)```',b,re.S).group(1)
(p/'client.rs').write_text(block('client.rs')); (p/'native.cpp').write_text(block('native.cpp'))
f=p/'fixtures'; f.mkdir(exist_ok=True)
base=block('fixtures/new_query_yes.conf'); named=block('fixtures/new_named_forward.conf')
cases=[]
def add(name,text,uri='/fruit?basket_02=MANGO&basket_11=PLUM',methods=['NECTARINE','MANGO','NECTARINE']):
 (f/(name+'.conf')).write_text(text); cases.append(dict(name=name,uri=uri,methods=methods))
add('public_pattern',base);add('public_literal',base.replace('ARGS_GET:/^basket_/','ARGS_GET:basket_02'))
add('public_pattern_miss',base.replace('@streq MANGO','@streq LYCHEE'));add('public_literal_miss',base.replace('ARGS_GET:/^basket_/','ARGS_GET:basket_02').replace('@streq MANGO','@streq LYCHEE'))
# Simple selected action, independently expanded immediate and later readbacks.
simple=base.replace(",chain\"\nSecRule REQUEST_METHOD \"@streq NECTARINE\" \"setvar:TX.query_seen=%{MATCHED_VAR}\"",",setvar:TX.query_seen=%{MATCHED_VAR}\"")
add('simple_pattern',simple);add('simple_literal',simple.replace('ARGS_GET:/^basket_/','ARGS_GET:basket_02'))
add('pattern_missing',base,'/fruit?crate=MANGO')
add('pattern_reverse',base,'/fruit?basket_11=PLUM&basket_02=MANGO')
add('pattern_same_name_repeated',base,'/fruit?basket_02=MANGO&basket_02=MANGO')
add('pattern_renamed',base.replace('basket_','orchard_').replace('MANGO','PAPAYA'),'/fruit?orchard_07=PAPAYA&orchard_09=FIG')
add('pattern_suffix',base.replace('/^basket_/','/_02$/'))
add('pattern_exact_regex',base.replace('/^basket_/','/^basket_02$/'))
add('literal_missing',base.replace('ARGS_GET:/^basket_/','ARGS_GET:basket_02'),'/fruit?crate=MANGO')
# #1023 repeated named positive candidate effects: exact public named fixture, three supplied URIs.
for name,uri in [('named_forward','/fruit?crate=MANGO&crate=PLUM'),('named_reverse','/fruit?crate=PLUM&crate=MANGO'),('named_one','/fruit?crate=MANGO&crate=FIG'),('named_equal','/fruit?crate=MANGO&crate=MANGO'),('named_absent','/fruit')]: add(name,named,uri)
# Reconstructed from full public #1023/#1033 textual negative control, not archival bytes.
negative='''SecRuleEngine On
SecAction "id:210200,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.children=0"
SecRule ARGS_GET:fruit "!@streq kiwi" "id:210201,phase:1,pass,log,msg:'negative-chain',setvar:TX.hits=+1,chain"
SecRule REQUEST_METHOD "@streq GET" "setvar:TX.children=+1"
SecAction "id:210202,phase:1,pass,log,msg:'negative-immediate',logdata:'hits=%{TX.hits};children=%{TX.children}'"
SecAction "id:210203,phase:2,pass,log,msg:'negative-later',logdata:'hits=%{TX.hits};children=%{TX.children}'"
'''
for name,uri in [('negative_repeat','/basket?fruit=skip&fruit=skip'),('negative_all_match','/basket?fruit=kiwi&fruit=kiwi'),('negative_absent','/basket'),('negative_mixed','/basket?fruit=kiwi&fruit=plum&fruit=plum')]: add(name,negative,uri,['GET','GET','GET'])
(p/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
