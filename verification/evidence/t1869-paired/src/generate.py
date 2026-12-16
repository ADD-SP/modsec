from pathlib import Path
import json, itertools, hashlib
base=Path(__file__).resolve().parents[1]
root=base/'fixtures'; root.mkdir(parents=True,exist_ok=True)
ends={'eof':b'','lf':b'\n','crlf':b'\r\n'}
manifest=[]
prefix=b'''SecRuleEngine On
SecRule REQUEST_METHOD "@streq PUT" "id:98101,phase:1,pass,log,setvar:tx.fruit=pear,msg:'apple'"
SecRule REQUEST_URI "@streq /orchard" "id:98102,phase:1,pass,log,msg:'plum'"
SecRule TX:fruit "@streq pear" "id:98104,phase:1,pass,log,msg:'readback',logdata:'%{TX.fruit}'"
'''
def terminal(label,ending=b'',continuation=b'\n',complete=False,unknown=False):
    return b'SecRule REQUEST_METHOD \\'+continuation+b'  "@streq PUT" "id:98103,phase:1,pass,log,setvar:tx.late=medlar,'+(b'unknown:1,' if unknown else b'')+b"msg:'"+label.encode()+(b"'" if complete else b'')+b'"'+ending
def case(name,files):
    p=root/name;p.mkdir(exist_ok=True)
    for f,data in files.items():(p/f).write_bytes(data)
    manifest.append({'case':name,'input':str(Path('fixtures')/name/'root.conf'),'files':{f:{'hex':d.hex(),'sha256':hashlib.sha256(d).hexdigest()} for f,d in files.items()}})
# Six earlier-Include controls for each continuation: EOF child is the newly regressed pair.
for cont in ['lf','crlf']:
    for c,e in ends.items():
        for earlier in ['lf','crlf']:
            case(f'sibling-{cont}-child-{c}-earlier-{earlier}',{'root.conf':prefix+b'Include empty.conf'+ends[earlier]+b'Include terminal.conf\n','empty.conf':b'# ordinary harmless comment'+ends[earlier],'terminal.conf':terminal('feijoa-95!',e,ends[cont])})
for c,p in itertools.product(ends,repeat=2):
    case(f'elderberry-child-{c}-parent-{p}',{'root.conf':prefix+b'Include terminal.conf'+ends[p],'terminal.conf':terminal('elderberry-42!',ends[c])})
for c,m,r in itertools.product(ends,repeat=3):
    case(f'deep-child-{c}-middle-{m}-root-{r}',{'root.conf':prefix+b'Include middle.conf'+ends[r],'middle.conf':b'Include terminal.conf'+ends[m],'terminal.conf':terminal('rambutan',ends[c])})
for e,v in ends.items():
    case('complete-'+e,{'root.conf':prefix+b'Include empty.conf\r\nInclude terminal.conf\n','empty.conf':b'# harmless\r\n','terminal.conf':terminal('feijoa-95!',v,complete=True)})
    case('direct-'+e,{'root.conf':prefix+terminal('bilberry-7!',v)})
case('unknown-action',{'root.conf':prefix+b'Include terminal.conf\n','terminal.conf':terminal('quince-8!#2',unknown=True)})
case('followed-declaration',{'root.conf':prefix+b'Include terminal.conf\n','terminal.conf':terminal('feijoa-95!',b'\n')+b'SecRule REQUEST_METHOD "@streq POST" "id:98105,phase:1,pass,log,msg:\'guava\'"\n'})
for cont in ['lf','crlf']:
    for comment in ['harmless','ordinary']:
        case(f'exact-{comment}-{cont}',{'root.conf':b'Include empty.conf\r\nInclude terminal.conf\n','empty.conf':b'# '+comment.encode()+b' comment\r\n','terminal.conf':b'SecRuleEngine On\n'+terminal('feijoa-95!',continuation=ends[cont]).replace(b'PUT',b'GET').replace(b'98103',b'76212').replace(b'setvar:tx.late=medlar,',b'')})
for entry in manifest:
    entry['method']='GET' if entry['case'].startswith('exact-') else 'PUT'
(base/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(len(manifest))
