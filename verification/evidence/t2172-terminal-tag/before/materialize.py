from pathlib import Path
import sys,json,hashlib
root=Path(sys.argv[1]).resolve(); root.mkdir(parents=True,exist_ok=True)
manifest=[]
for ending,e in [('lf','\n'),('crlf','\r\n')]:
 for form in ['open','closed']:
  d=root/(ending+'-'+form);d.mkdir(exist_ok=True)
  parent=e.join(['SecRuleEngine On','SecRule REQUEST_METHOD "@streq GET" "id:92801,phase:1,pass,log,msg:\'apple\',tag:\'apple\'"','Include pear.conf',''])
  child=e.join(['# pear','SecRule REQUEST_METHOD "@streq GET" "id:92802,phase:1,pass,log,msg:\'pear\',tag:\'nectarine"','plum']) if form=='open' else e.join(['# pear','SecRule REQUEST_METHOD "@streq GET" "id:92802,phase:1,pass,log,msg:\'pear\',tag:\'plum\'"'])
  for n,s in [('apple.conf',parent),('pear.conf',child)]: (d/n).write_bytes(s.encode())
  manifest.append(str(d))
(root/'manifest').write_text('\n'.join(manifest)+'\n')
(root/'inputs.json').write_text(json.dumps([{'path':str(p.relative_to(root)),'hex':p.read_bytes().hex(),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for p in sorted(root.glob('*/*.conf'))],indent=2)+'\n')
