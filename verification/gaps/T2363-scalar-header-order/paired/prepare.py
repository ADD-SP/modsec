from pathlib import Path
import hashlib
root=Path(__file__).parent
s=(root/'public-comment.md').read_text().split('```apache\n')[1].split('```')[0]
assert (root/'inputs/header-order-minimal.conf').read_bytes()==s.encode()
print('public fenced block SHA256',hashlib.sha256(s.encode()).hexdigest())
for tag,name,msg,quoted,orig,updated in [('quince','X-Quince','QuInCe',False,False,True),('quince-quoted','X-Quince','QuInCe',True,False,True),('peach','X-Peach','PeAcH',False,False,True),('plum-quoted','X-Plum','PlUm',True,False,True),('original-only','X-Quince','QuInCe',False,True,False),('both','X-Quince','QuInCe',False,True,True),('nonmatch-label','X-Quince','QuInCe',False,False,True)]:
 c=s.replace('X-Quince',name).replace('X-QUINCE',name.upper()).replace('QuInCe',msg)
 if quoted:c=c.replace(f'{msg} REQUEST_HEADERS:{name}',f'"{msg}" "REQUEST_HEADERS:{name}"')
 if orig:c=c.replace('TX.kernel=lime','TX.kernel=rambutan')
 if not updated:c='\n'.join(l for l in c.splitlines() if not l.startswith('SecRuleUpdate'))+'\n'
 if tag=='nonmatch-label':c=c.replace('ByMsg QuInCe','ByMsg quince')
 c+='SecRule TX:n "@ge 0" "id:954005,phase:2,pass,log,msg:\'count-path\',logdata:\'%{TX.n}|%{TX.path}\'"\n'
 c+='SecRule REQUEST_METHOD "@streq POST" "id:954006,phase:1,pass,log,msg:\'method-post\'"\n'
 c+='SecRule REQUEST_URI "@streq /grove" "id:954007,phase:1,pass,log,msg:\'uri-grove\'"\n'
 (root/f'inputs/{tag}.conf').write_text(c)
# Shared file used literally by both clients, sequential fresh transactions per config.
for conf in sorted((root/'inputs').glob('*.conf')):
 name='X-Peach' if conf.stem=='peach' else 'X-Plum' if conf.stem=='plum-quoted' else 'X-Quince'
 u=name.upper()
 rows=[('upper-first',f'{u}=rambutan;{name}=rambutan'),('lower-first',f'{name}=rambutan;{u}=rambutan'),('single-upper',f'{u}=rambutan'),('single-lower',f'{name}=rambutan'),('same-hits',f'{name}=rambutan;{name}=rambutan'),('hit-miss',f'{name}=rambutan;{name}=lime'),('miss-hit',f'{name}=lime;{name}=rambutan'),('nonmatch',f'{name}=lime'),('missing','-'),('empty',f'{name}='),('fresh-upper-first',f'{u}=rambutan;{name}=rambutan'),('fresh-missing','-')]
 (root/f'inputs/{conf.stem}.tsv').write_text(''.join(f'{label}\tPOST\t/grove\t{headers}\n' for label,headers in rows))
