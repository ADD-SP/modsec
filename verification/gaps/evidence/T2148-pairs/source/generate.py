from pathlib import Path
import hashlib,json
root=Path(__file__).resolve().parents[1]; f=root/'fixtures'; f.mkdir(exist_ok=True)
manifest=[]
for key,a,b,base in [('harvest','Guava','Lime',214800),('orchard','Apricot','Melon',214900)]:
 rows=[f'/basket?{key}={a}&{key}={b}',f'/basket?{key}={b}&{key}={a}',f'/basket?{key}={a}&{key}={a}',f'/basket?{key}={a.lower()}&{key}={b.lower()}',f'/basket?{key}={a}&{key}={a}&{key}={b}',f'/basket?other=Fig&{key}={a}&other=Pear&{key}={b}&other=Plum',f'/basket?{key}={a.lower()}&{key}={a}&{key}={b.lower()}&{key}={b}',f'/basket?{key}={a}',f'/basket?{key}={a.lower()}',f'/basket?{key}=Plum&{key}={a}',f'/basket?{key}=', '/basket',f'/basket?{key.upper()}={a}&{key}={b}',f'/basket?{key}={a}&{key}={b}',f'/basket?{key}=Plum',f'/basket?{key}={a}&{key}={a}&{key}={a}&{key}={b}&{key}={b}&{key}={a}']
 (f/f'{key}.uris').write_text('\n'.join(rows)+'\n')
 configs=[(f'mm{mm}-cap{cap}-lower{lo}',mm,cap,'t:none'+(',t:lowercase' if lo else ''),f'{a}|{a.lower()}|{b}|{b.lower()}') for mm in [0,1] for cap in [0,1] for lo in [0,1]]
 configs += [('repeat-lower',1,1,'t:none,t:lowercase,t:lowercase',f'{a}|{a.lower()}|{b}|{b.lower()}'),('identity-trim',1,1,'t:none,t:trim',f'{a}|{a.lower()}|{b}|{b.lower()}'),('alternate-success',1,1,'t:none,t:lowercase,t:uppercase',f'{a.lower()}|{b.lower()}'),('return-lower',1,1,'t:none,t:lowercase,t:uppercase,t:lowercase',f'{a.lower()}|{b.lower()}')]
 for tag,mm,cap,tr,rx in configs:
  name=f'{key}-{tag}'
  opts=(',multiMatch' if mm else '')+(',capture' if cap else '')
  witness='n=%{TX.n};path=%{TX.path};pairs=%{TX.pairs};c0=%{TX.0};c1=%{TX.1}'
  text='SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecAuditEngine Off\n'
  text+=f'SecAction "id:{base},phase:1,pass,nolog,setvar:TX.n=0,setvar:TX.path=seed,setvar:TX.pairs=start,setvar:TX.0=initial0,setvar:TX.1=initial1"\n'
  text+=f'SecRule ARGS_GET:{key} "@rx ^({rx})$" "id:{base+1},phase:1,pass,log{opts},{tr},setvar:TX.n=+1,setvar:TX.pairs=%{{TX.pairs}}[%{{TX.path}}/%{{MATCHED_VAR}}],setvar:TX.path=%{{TX.path}}>%{{MATCHED_VAR}},msg:fruit,logdata:\'v=%{{MATCHED_VAR}};{witness}\'"\n'
  for phase,offset in [(1,11),(2,12),(5,15)]:
   text+=f'SecAction "id:{base+offset},phase:{phase},pass,log,msg:witness{phase},logdata:\'{witness}\'"\n'
  (f/f'{name}.conf').write_text(text)
  manifest.append(dict(name=name,rules=f'{name}.conf',inputs=f'{key}.uris',event_id=base+1,multi=mm,capture=cap,transforms=tr))
(root/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
(root/'hashes.json').write_text(json.dumps({p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(f.iterdir())},indent=2)+'\n')
