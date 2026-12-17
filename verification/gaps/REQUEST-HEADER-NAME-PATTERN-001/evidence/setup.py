from pathlib import Path
import re,hashlib,json
r=Path('/tmp/t2307-evidence')
s=(r/'public-comment.md').read_text()
for name,lang in [('rules.conf','apache'),('inputs.tsv','text')]:
 m=re.search(r'<details><summary>Final '+re.escape(name)+r'</summary>\s*\n\x60\x60\x60'+lang+r'\n(.*?)\n\x60\x60\x60',s,re.S)
 assert m,name
 b=m.group(1).encode(); (r/('public-'+name)).write_bytes(b)
 print(name,hashlib.sha256(b).hexdigest())
lines=(r/'public-rules.conf').read_text().splitlines(True)
# Exact request-only projection: drop body directives, phase 3, mixed selector's reset/rule/effect.
req=''.join(l for l in lines if l.startswith('SecRuleEngine') or (('phase:1,' in l) and not any('id:'+str(i)+',' in l for i in [780210,780211,780250])))
for variant in ['nested','flat','altered']:
 d=r/variant;d.mkdir(exist_ok=True)
 rules=req if variant=='nested' else req.replace('((Salak))','Salak')
 inputs=(r/'public-inputs.tsv').read_text()
 if variant=='altered':
  rules=rules.replace('Salak','Durian').replace('salak','durian').replace('Sapote','Rambutan').replace('sapote','rambutan').replace('feijoa','pear')
  inputs=inputs.replace('Salak','Durian').replace('salak','durian').replace('SaLaK','DuRiAn').replace('Sapote','Rambutan').replace('Feijoa','Pear')
 (d/'rules.conf').write_text(rules);(d/'inputs.tsv').write_text(inputs)
(r/'manifest.json').write_text(json.dumps({str(p.relative_to(r)):hashlib.sha256(p.read_bytes()).hexdigest() for p in r.glob('*/*') if p.is_file()},indent=2)+'\n')
