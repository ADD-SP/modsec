from pathlib import Path
import re,hashlib,json
p=Path(__file__).resolve().parent
body=(p/'public-7800732748.md').read_text()
verified={}
for name,lang in [('shared.conf','apache'),('inputs.uris','text'),('client.rs','rust'),('native.cpp','cpp')]:
    raw=re.search('~~~'+lang+'\n([\\s\\S]*?)~~~',body).group(1).encode()
    assert (p/name).read_bytes()==raw
    verified[name]={'sha256':hashlib.sha256(raw).hexdigest(),'bytes':len(raw),'matches_public_fence':True}
(p/'public-extraction.json').write_text(json.dumps(verified,indent=2)+'\n')
base=(p/'shared.conf').read_text(); inputs=(p/'inputs.uris').read_text()
variants={'lower':'/^hamper$/','mixed':'/^HaMpEr$/','reset-lower':'/(?-i)^hamper$/','reset-mixed':'/(?-i)^HaMpEr$/','literal':'HaMpEr'}
for key,pattern in variants.items():
    (p/(key+'.conf')).write_text(base.replace('/^hamper$/',pattern))
(p/'extended.uris').write_text(inputs+'/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT\n/market?HaMpEr=APRICOT&hamper=PLUM&HaMpEr=PEACH\n/market?other=PLUM&other=PEACH\n')
for key in variants:
    s=(p/(key+'.conf')).read_text().replace('hamper','basket').replace('HaMpEr','BaSkEt').replace('22550','22680')
    (p/('altered-'+key+'.conf')).write_text(s)
(p/'altered.uris').write_text((p/'extended.uris').read_text().replace('HaMpEr','BaSkEt').replace('hamper','basket').replace('HAMPER','BASKET').replace('APRICOT','MANGO').replace('PLUM','PEAR').replace('PEACH','MELON'))
cases=[['public','shared.conf','inputs.uris']]+[[k,k+'.conf','extended.uris'] for k in variants]+[['altered-'+k,'altered-'+k+'.conf','altered.uris'] for k in variants]
# Already-working ARGS_GET value and numeric count witness control; metadata retained, never projected away as full equality.
(p/'values.conf').write_text(base.replace('ARGS_GET_NAMES','ARGS_GET').replace('@rx (?i)^hamper$','@streq APRICOT'))
cases.append(['values','values.conf','extended.uris'])
(p/'cases.json').write_text(json.dumps(cases,indent=2)+'\n')
