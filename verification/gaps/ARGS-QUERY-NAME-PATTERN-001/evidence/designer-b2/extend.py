from pathlib import Path
import json
p=Path('/tmp/t2122-evidence');cs=json.loads((p/'inputs.json').read_text());f=p/'fixtures'
def add(name,text,uri):
 (f/(name+'.conf')).write_text(text);cs.append(dict(name=name,uri=uri,methods=['NECTARINE','MANGO','NECTARINE']))
named=(f/'named_forward.conf').read_text()
add('pattern_candidates',named.replace('ARGS_GET:crate','ARGS_GET:/^basket_/'),'/fruit?basket_02=MANGO&basket_11=PLUM')
add('pattern_candidates_reverse',named.replace('ARGS_GET:crate','ARGS_GET:/^basket_/'),'/fruit?basket_11=PLUM&basket_02=MANGO')
add('pattern_repeat_mixed',named.replace('ARGS_GET:crate','ARGS_GET:/^basket_/'),'/fruit?basket_02=MANGO&basket_02=PLUM')
base=(f/'public_pattern.conf').read_text()
count=base.replace('ARGS_GET:/^basket_/ "@streq MANGO"','&ARGS_GET:/^basket_/ "@eq 2"')
add('count_pattern',count,'/fruit?basket_02=MANGO&basket_11=PLUM')
add('count_pattern_missing',count,'/fruit?crate=MANGO')
add('count_literal',count.replace('&ARGS_GET:/^basket_/','&ARGS_GET:basket_02'),'/fruit?basket_02=MANGO&basket_02=PLUM')
(p/'inputs.json').write_text(json.dumps(cs,indent=2)+'\n')
