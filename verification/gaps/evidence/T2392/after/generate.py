from pathlib import Path
import hashlib,json
p=Path(__file__).parent
pub=(p/'public-comment.txt').read_text().split('```apache\n')[1].split('```')[0]
assert (p/'public.conf').read_text()==pub
configs={'public':pub,'anchored':pub.replace('/^X-.*$/','/^X-Crate$/'),'literal':pub.replace('/^X-.*$/','X-Crate'),'predicate':pub.replace('@rx .*','@streq apricot')}
base=[('x-crate','fig'),('X-Other','guava'),('X-Crate','apricot')]
cases={'mixed':base,'reverse':base[::-1],'alter-other':[base[0],('X-Else','guava'),base[2]],'same-spelling':[('X-Crate','fig'),base[1],base[2]],'changed-last':[base[0],base[1],('X-Crate','papaya')],'empty':[]}
for k,v in configs.items():(p/(k+'.conf')).write_text(v)
for k,v in cases.items():(p/(k+'.tsv')).write_text(''.join(a+'\t'+b+'\n' for a,b in v))
(p/'cases.txt').write_text(''.join(c+'\t'+h+'\n' for c in configs for h in cases))
(p/'input-hashes.json').write_text(json.dumps({f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(p.glob('*')) if f.suffix in ['.conf','.tsv']},indent=2)+'\n')
