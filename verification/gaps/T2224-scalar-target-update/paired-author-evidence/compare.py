from pathlib import Path
import json,sys,collections
root=Path(__file__).parent
def parse(path):
    records={};loads={}
    for row in path.read_text().splitlines():
        f=row.split('\t')
        if f[0]=='LOAD':loads[f[1]]=f[2:]
        if f[0]=='CASE':records[tuple(f[1:3])]={'case':f[3:],'messages':[]}
        if f[0]=='MESSAGE':records[tuple(f[1:3])]['messages'].append(f[3:])
    return loads,records
suffix=sys.argv[1] if len(sys.argv)>1 else 'before'
rl,r=parse(root/f'rust-{suffix}.raw'); nl,n=parse(root/'native.raw')
report={'rust':rl,'native':nl,'agreements':{},'differences':[]}
for config in nl:
    same=0;total=0
    for key in n:
        if key[0]!=config: continue
        total+=1
        if key not in r: report['differences'].append({'config':key[0],'case':key[1],'rust':'missing'});continue
        rm,nm=r[key]['messages'],n[key]['messages']
        if rm==nm:same+=1
        else:report['differences'].append({'config':key[0],'case':key[1],'rust':rm,'native':nm})
    report['agreements'][config]=[same,total]
(root/f'comparison-{suffix}.json').write_text(json.dumps(report,indent=2)+'\n')
for name,(_,rs) in [('rust', (rl,r)),('native',(nl,n))]:
    (root/f'{name}-{suffix}.normalized.json').write_text(json.dumps([{'config':k[0],'case':k[1],'messages':v['messages']} for k,v in rs.items()],indent=2)+'\n')
print(json.dumps({'agreements':report['agreements'],'different_projections':len(report['differences'])}))
for label in ['public-minimal','both','query-dupe','form-dupe','changed-both']:
 for k in n:
    if k[1]==label and ((label=='public-minimal' and k[0]=='minimal') or (label=='changed-both' and k[0]=='changed') or (label not in ['public-minimal','changed-both'] and k[0]=='ordinary')):
      print(k,'RUST',r.get(k,{}).get('messages'),'NATIVE',n[k]['messages'])
