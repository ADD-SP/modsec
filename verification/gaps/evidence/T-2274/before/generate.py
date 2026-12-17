from pathlib import Path
import re,hashlib
p=Path(__file__).parent
b=(p/'public-comment.txt').read_text(); fence=re.search(r'```apache\n(.*?)```',b,re.S).group(1)
(p/'cases/public-item1.conf').write_text(fence)
assert hashlib.sha256(fence.encode()).hexdigest()=='51ceaf1e05ffb70444d76e8e5723b315fc7ec41904cf122d338f3153f6c8b1cb'
base='''SecRuleEngine On
SELECT
SecRule REQUEST_METHOD "@streq POST" "id:984001,phase:1,pass,log,setvar:RESOURCE.seed=fig,msg:'write'"
SecRule REQUEST_METHOD "@streq PUT" "id:984002,phase:1,pass,log,setvar:RESOURCE.seed=lemon,msg:'rewrite'"
AFTERSELECT
SecAction "id:984004,phase:1,pass,log,msg:'read=%{RESOURCE.seed}',logdata:'%{RESOURCE:seed}'"
SecRule &RESOURCE:seed "@eq 1" "id:984005,phase:1,pass,log,msg:'count-one'"
SecRule &RESOURCE:seed "@eq 0" "id:984006,phase:1,pass,log,msg:'count-zero'"
SecRule RESOURCE:seed "@streq fig" "id:984007,phase:1,pass,log,msg:'fig'"
SecRule RESOURCE:seed "@streq lemon" "id:984008,phase:1,pass,log,msg:'lemon'"
SecRule RESOURCE:seed "@streq kiwi" "id:984009,phase:1,pass,log,msg:'negative-kiwi'"
SecRule RESOURCE:absent "!@streq kiwi" "id:984010,phase:1,pass,log,msg:'absent-negative'"
SecRule &RESOURCE:absent "@eq 0" "id:984011,phase:1,pass,log,msg:'absent-zero'"
SecRule RESOURCE:seed "@streq fig" "id:984012,phase:2,pass,log,msg:'later-fig'"
SecRule RESOURCE:seed "@streq lemon" "id:984013,phase:2,pass,log,msg:'later-lemon'"
SecAction "id:984014,phase:2,pass,log,msg:'later=%{RESOURCE.seed}',logdata:'%{RESOURCE:seed}'"
SecRule REQUEST_METHOD "@streq GET" "id:984015,phase:1,pass,log,msg:'method-GET'"
SecRule REQUEST_URI "@beginsWith /orchard/" "id:984016,phase:1,pass,log,msg:'uri-orchard'"
'''
forms={'computed':'setvar:TX.bucket=%{TX.absent},initcol:resource=%{TX.bucket}', 'missing':'initcol:resource=%{TX.missing}', 'header':'initcol:resource=%{REQUEST_HEADERS:X-Label}', 'explicit-empty':'setvar:TX.bucket=,initcol:resource=%{TX.bucket}', 'named':'initcol:resource=lime-crate','dynamic-named':'setvar:TX.bucket=lime-crate,initcol:resource=%{TX.bucket}'}
rows=['case\ttx\tmethod\turi\troute\tlabel']
def add(case,seq):
 for i,(m,route,label) in enumerate(seq):rows.append(f'{case}\t{i}\t{m}\t/orchard/fig?q=apricot&q=papaya\t{route}\t{label}')
add('public-item1',[('GET','-','-')])
for name,act in forms.items():
 select=f'SecRule REQUEST_HEADERS:X-Route "@streq go" "id:984000,phase:1,pass,log,{act},msg:\'select\'"'
 for order in ['before','after']:
  case=name+'-'+order
  text=base.replace('AFTERSELECT',select if order=='after' else '').replace('SELECT',select if order=='before' else '')
  (p/f'cases/{case}.conf').write_text(text)
  # Public reconstruction first three: write unbound, selected GET, final unselected GET.
  add(case,[('POST','-','-'),('GET','go','~'),('GET','-','-'),('PUT','go','~'),('GET','go','~'),('GET','-','-'),('GET','go','pear-crate'),('GET','go','-')])
# Explicit empty before any write, then unselected/selected reads and named isolation.
for name in ['computed','header','explicit-empty']:
 case=name+'-empty-first'
 (p/f'cases/{case}.conf').write_text((p/f'cases/{name}-before.conf').read_text())
 add(case,[('POST','go','~'),('GET','-','-'),('GET','go','~'),('GET','go','pear-crate'),('GET','go','-')])
# Altered ordinary labels independently discriminate hard-coded labels/IDs.
case='altered-computed'
(p/f'cases/{case}.conf').write_text((p/'cases/computed-before.conf').read_text().replace('seed','pulp').replace('fig','plum').replace('lemon','mango').replace('kiwi','quince').replace('984','985'))
add(case,[('POST','-','-'),('GET','go','~'),('GET','-','-'),('PUT','go','~'),('GET','go','~'),('GET','-','-')])
(p/'inputs.tsv').write_text('\n'.join(rows)+'\n')
