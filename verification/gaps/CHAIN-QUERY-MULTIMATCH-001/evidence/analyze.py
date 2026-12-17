import pathlib,json
q=pathlib.Path(__file__).resolve().parent; p=q/'evidence'
ns={'__file__':str(p/'compare.py')};exec((p/'compare.py').read_text().split('out=[]')[0],ns);read=ns['read']
allrows=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 n=read(p/'raw'/f'native-{f.stem}.tsv');a=read(p/'raw'/f'production-{f.stem}.tsv');b=read(p/'raw'/f'before-{f.stem}.tsv')
 assert len(n)==len(a)==len(b)==18
 print(f.stem,'before',sum(x['messages']==y['messages'] for x,y in zip(n,b)),'after',sum(x['messages']==y['messages'] for x,y in zip(n,a)))
 for x,y,z in zip(n,a,b):
  assert x['uri']==y['uri']==z['uri']
  valid=len(x['stages'])==len(y['stages'])==6 and all(s[1]=='1' for s in x['stages']) and all(s[1]=='Continue' for s in y['stages']) and x['uri_return']=='1'
  expected=([213590] if x['uri']=='/known-answer' else [])+[213591,213592]
  known=lambda r:[m['id'] for m in r['messages'] if m['id']>=213590]
  allrows.append(dict(fixture=f.stem,native=x,before=z,production_after=y,equal_before=x['messages']==z['messages'],equal_after=x['messages']==y['messages'],adapter_assertions=valid and known(x)==known(y)==expected))
(q/'comparison.json').write_text(json.dumps(allrows,indent=2)+'\n')
print('TOTAL',len(allrows),'before',sum(r['equal_before'] for r in allrows),'after',sum(r['equal_after'] for r in allrows),'regressed',sum(r['equal_before'] and not r['equal_after'] for r in allrows),'adapter_assertions',all(r['adapter_assertions'] for r in allrows))
for r in allrows:
 if r['fixture']=='chain' and r['native']['index'] in [0,1,2]:
  print('\nINPUT',r['native']['uri'])
  for side in ['native','before','production_after']:
   print(side,[(m['id'],m['message'],m['logdata']) for m in r[side]['messages']])
