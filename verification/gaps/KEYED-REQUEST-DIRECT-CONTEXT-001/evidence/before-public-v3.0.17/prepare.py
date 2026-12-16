from pathlib import Path
p=Path('/tmp/t1586-before')
s=p.joinpath('inputs.tsv').read_text().replace('\\t','\t')
s='\n'.join(x for x in s.split('only-a\t')[0].splitlines() if x)+'\n'
s+='only-a\tX-Guava\tRambutan\tX-Pomelo\tPebble\nonly-b\tX-Guava\tPebble\tX-Pomelo\tSalak\nboth-negative\tX-Guava\tPebble\tX-Pomelo\tPebble\n'
p.joinpath('inputs.tsv').write_text(s)
r=p.joinpath('rust.rs').read_text().replace('use modsec::collections::GlobalCollection;\n','').replace('let globals=GlobalCollection::new();','').replace('.with_global_state(&globals)','')
p.joinpath('rust.rs').write_text(r)
p.joinpath('product/crates/modsec/examples/t1586_before.rs').write_text(r)
base=p.joinpath('single-none.conf').read_text().replace("msg:'direct'","msg:'direct n=%{MATCHED_VAR_NAME};v=%{MATCHED_VAR}'")
for order,target in [('single','REQUEST_HEADERS:x-guava'),('ab','REQUEST_HEADERS:x-guava|REQUEST_HEADERS:x-pomelo'),('ba','REQUEST_HEADERS:x-pomelo|REQUEST_HEADERS:x-guava')]:
 for transform in ['none','lowercase']:
  b=base.replace('SecRule REQUEST_HEADERS:x-guava "@unconditionalMatch"',f'SecRule {target} "@unconditionalMatch"')
  b='\n'.join(line.replace('t:none',f't:{transform}') if 'id:95710,' in line or 'id:95732,' in line else line for line in b.split('\n'))
  p.joinpath(f'{order}-{transform}.conf').write_text(b)
  if order!='single':
   b=b.replace('@unconditionalMatch" "id:95710','@rx ^(?i:rambutan|soursop|salak|longan|feijoa|jujube|tamarind|mangosteen)$" "id:95710')
   p.joinpath(f'{order}-match-{transform}.conf').write_text(b)
p.joinpath('legacy.tsv').write_text('both-unique\tX-Fruit-A\tapple\tX-Fruit-B\tapple\nonly-a\tX-Fruit-A\tapple\tX-Fruit-B\tpear\nonly-b\tX-Fruit-A\tpear\tX-Fruit-B\tapple\nboth-interleaved\tX-Fruit-A\tpear\tX-Fruit-B\tapple\tX-Fruit-A\tapple\tX-Fruit-B\tpear\nboth-interleaved-reverse\tX-Fruit-B\tpear\tX-Fruit-A\tapple\tX-Fruit-B\tapple\tX-Fruit-A\tpear\nfresh\n')
for o,t in [('ab','REQUEST_HEADERS:X-Fruit-A|REQUEST_HEADERS:X-Fruit-B'),('ba','REQUEST_HEADERS:X-Fruit-B|REQUEST_HEADERS:X-Fruit-A')]:
 p.joinpath(f'legacy-{o}.conf').write_text('SecRuleEngine On\nSecRule '+t+' "@streq apple" "id:14656,phase:1,pass,log,msg:\'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}\',logdata:\'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}\'"\n')
