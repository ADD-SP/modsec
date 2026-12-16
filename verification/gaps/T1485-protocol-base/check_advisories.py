"""Read-only exact-version advisory metadata query; no exploit or network test."""
from concurrent.futures import ThreadPoolExecutor
import json, urllib.request, urllib.parse
from pathlib import Path
root=Path(__file__).resolve().parent
metadata=json.load(open('/tmp/t1485-metadata.json'))
packages=[(p['name'],p['version']) for p in metadata['packages'] if p['source']]
def query(p):
    name,version=p
    url='https://api.github.com/advisories?'+urllib.parse.urlencode({'ecosystem':'rust','affects':name+'@'+version,'per_page':'100'})
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={'User-Agent':'local-source-metadata-review','Accept':'application/vnd.github+json'}), timeout=25) as f:
            rows=json.load(f)
        return {'name':name,'version':version,'url':url,'status':'ok','published_advisories':[{'ghsa_id':r['ghsa_id'],'published_at':r['published_at'],'summary':r['summary']} for r in rows]}
    except Exception as e: return {'name':name,'version':version,'url':url,'status':'query-unavailable','error':str(e)}
with ThreadPoolExecutor(max_workers=5) as pool: results=list(pool.map(query,packages))
(root/'advisory-check.json').write_text(json.dumps(results,indent=2)+'\n')
print('exact existing lock versions checked:',len(results),'available:',sum(r['status']=='ok' for r in results),'unavailable:',sum(r['status']!='ok' for r in results),'advisory entries:',sum(len(r.get('published_advisories',[])) for r in results))
