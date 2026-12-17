from pathlib import Path
import re,json,hashlib
p=Path('/tmp/t2373-pair'); public=p.joinpath('public-7805910359.md').read_text()
for name in ['lower.conf','new.uris','client.rs','native.cpp']:
 text=re.search(r'<details><summary>'+re.escape(name)+r'</summary>\n\n```[^\n]*\n(.*?)```',public,re.S).group(1)
 p.joinpath(name).write_text(text)
 assert p.joinpath(name).read_text()==text
p.joinpath('public-block-hashes.json').write_text(json.dumps({n:hashlib.sha256(p.joinpath(n).read_bytes()).hexdigest() for n in ['lower.conf','new.uris','client.rs','native.cpp']},indent=2))
# Additional explicit finite benign fruit discriminators, same files for both consumers.
p.joinpath('extra.uris').write_text('\n'.join(['/orchard?mango=PLUM&melon=GUAVA&mango=PEACH','/orchard?melon=PEACH&mango=GUAVA&melon=PLUM','/orchard?mulberry=GUAVA&mandarin=PLUM&mulberry=PEACH','/orchard?mandarin=PLUM&mulberry=GUAVA&mandarin=PEACH','/orchard?melon=GUAVA&melon=PLUM&melon=PEACH','/orchard?MeLoN=GUAVA&melon=PLUM&MeLoN=PEACH','/orchard?basket=GUAVA','/orchard?melon=GUAVA&mango=PLUM&melon=PEACH','/orchard?MeLoN=GUAVA'])+'\n')
base=p.joinpath('lower.conf').read_text()
for name,selector,operator in [('upper','/^M/','(?i)^(melon|mango)$'),('reset-lower','/(?-i)^m/','(?i)^(melon|mango)$'),('reset-upper','/(?-i)^M/','(?i)^(melon|mango)$'),('restricted','/^m/','(?i)^melon$'),('labels','/^m/','(?i)^(mulberry|mandarin)$'),('literal',':MeLoN','(?i)^(melon|mango)$')]:
 text=base.replace(':/^m/',selector if selector.startswith(':') else ':'+selector).replace('(?i)^(melon|mango)$',operator)
 p.joinpath(name+'.conf').write_text(text)
