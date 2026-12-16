from pathlib import Path
import re
P=Path(__file__).resolve().parent
checks=0
def check(value, label):
 global checks
 assert value,label
 checks+=1
def read(path):
 cases={}; stage=None
 for line in path.read_text().splitlines():
  if line.startswith('case='):
   name=line.split()[0][5:]; case={'stages':{},'polls':[]};cases[name]=case
  elif line.startswith('stage='):
   name=line.split()[0][6:]; stage={'line':line,'messages':[]};case['stages'][name]=stage
  elif line.startswith(' marker '):
   m=re.fullmatch(r' marker id=(\d+) msg="([^"]*)" data="([^"]*)"',line)
   check(m is not None, line);stage['messages'].append((int(m[1]),m[2],m[3]))
  elif line.startswith(' poll='): case['polls'].append(line)
  elif line.startswith('host_after='):case['host_after']=line
 return cases
rows=[line.split('\t') for line in (P/'inputs.tsv').read_text().splitlines()]
for config in ['Reject','ProcessPartial','minimal']:
 for mode in ['each','defer-p4','defer-p5']:
  cases=read(P/f'{config}.{mode}.stdout');check(len(cases)==len(rows),(config,mode,'count'))
  for name,media,body in rows:
   c=cases[name];st=c['stages'];selected=media=='text/plain'
   retained=body[:5] if selected and (config=='ProcessPartial' or len(body)<=5) else ''
   for stage in ['p4','p5']:
    check(f'managed_len={len(retained)} managed="{retained}"' in st[stage]['line'],(config,name,stage,'retained'))
    check('rc=1 ' in st[stage]['line'],(config,name,stage,'return'))
   p5=st['p5']['messages'];check((981501,f'P5<{retained}>',f'D5<{retained}>') in p5,(config,name,'p5 expansion'))
   check(c['host_after']==f'host_after="{body}"',(config,name,'host stable'))
   if config!='minimal':
    check((981301,'P3<>','D3<>') in st['p3']['messages'],(config,name,'p3 expansion'))
    check((981304,'PRESENT_P3','') in st['p3']['messages'],(config,name,'p3 present'))
    p4=st['p4']['messages']
    check(((981401,f'P4<{retained}>',f'D4<{retained}>') in p4)==selected,(config,name,'p4 selected'))
    check((981504,'PRESENT_P5','') in p5,(config,name,'p5 present'))
    check(not any(msg[0] in [981303,981403,981503] for msg in p5),(config,name,'never absent'))
    check(((981505,'EMPTY_P5','') in p5)==(retained==''),(config,name,'empty selector'))
    check(((981502,'PEAR_P5','PEAR_D5<pear>') in p5)==(retained=='pear'),(config,name,'pear selector'))
    check(p5[:len(p4)]==p4,(config,name,'retained earlier messages unchanged'))
   if 'no-append' not in name:
    expected_rc=0 if config=='ProcessPartial' and selected and len(body)>5 else 1
    check(f'rc={expected_rc} ' in st['append']['line'],(config,name,'append rc'))
   if mode=='each':
    active=[line for line in c['polls'] if 'active=1' in line]
    rejects=config!='ProcessPartial' and selected and len(body)>5
    check(bool(active)==rejects,(config,name,'immediate intervention'))
    if rejects:check(len(active)==1 and 'poll=append' in active[0] and 'status=403 disruptive=1' in active[0],(config,name,'reject intervention'))
for config in ['Reject','ProcessPartial']:
 cases=read(P/f'exact-repository-{config}.stdout')
 for name,c in cases.items():
  selected=name.startswith('text/plain');size=int(name.rsplit('-',1)[1]);body={4:'pear',5:'peach',6:'banana'}[size]
  retained=body[:5] if selected and (config=='ProcessPartial' or size<=5) else ''
  check((981501,'FRUIT_P5',retained) in c['stages']['p5']['messages'],(config,name,'original p5'))
print(f'PASS {checks} assertions; 117 enhanced/minimal native transactions and 12 exact-repository transactions; plus original copied fixture reruns retained separately.')
