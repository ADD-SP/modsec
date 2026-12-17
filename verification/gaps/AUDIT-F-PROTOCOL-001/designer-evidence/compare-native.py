from pathlib import Path
import re,json,sys
p=Path(__file__).parent
label=sys.argv[1] if len(sys.argv)>1 else 'before'
def read(path):
 out=[]
 for line in path.read_text().splitlines():
  a=line.split('\t')
  if a[0]=='TX':out.append({'id':a[1],'returns':a[2],'messages':[]})
  elif a[0]=='MSG':out[-1]['messages'].append([int(a[1]),bytes.fromhex(a[2]).decode()])
  elif a[0]=='RAW':
   raw=bytes.fromhex(a[1]);out[-1]['raw_hex']=a[1];sections={}
   hits=list(re.finditer(rb'^---(?:fruitbnd---)?([ABFZ])--\n',raw,re.M))
   for i,h in enumerate(hits):
    payload=raw[h.end():hits[i+1].start() if i+1<len(hits) else len(raw)]
    if h[1] in (b'B',b'F'):sections[h[1].decode()]=payload.rstrip(b'\n').decode('ascii')
   if 'after-native' in path.name:
    # B/F have no individual markers in the bounded Text projection.
    # Remove its A marker + single metadata line and final Z marker only.
    lines=raw.splitlines(keepends=True)
    assert lines[0]==b'--fruitbnd-A--\n' and lines[-1]==b'--fruitbnd-Z--\n'
    blocks=b''.join(lines[2:-1]).split(b'\n\n')
    assert blocks[-1]==b''
    blocks=blocks[:-1]
    keys=['B','F'] if any(m in path.name for m in ['BFZ','ABFZ']) else ['F']
    assert len(blocks)==len(keys)
    sections={k:v.decode('ascii') for k,v in zip(keys,blocks)}
   out[-1]['sections']=sections
 return out
all=[]
for mask in ['FZ','BFZ','ABFZ']:
 n=read(p/'records'/f'native-{mask}.out');r=read(p/'records'/f'{label}-{mask}.out')
 assert len(n)==len(r)==8
 for a,b in zip(n,r):
  assert a['id']==b['id']
  expected=[[892901,'apricot'],[892902,'nectarine']] if a['id']!='negative' else []
  all.append({'mask':mask,'id':a['id'],'native':a,'rust':b,'behavior_equal':a['sections']==b['sections'] and a['messages']==b['messages'],'known_message_assertion':a['messages']==b['messages']==expected})
(p/'records'/f'{label}-normalized.json').write_text(json.dumps(all,indent=2)+'\n')
for x in all:
 print(x['mask'],x['id'],'same='+str(x['behavior_equal']),'messages_known='+str(x['known_message_assertion']),repr(x['native']['sections']['F'].split('\n')[0]),repr(x['rust']['sections']['F'].split('\n')[0]))
