from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent
label=sys.argv[1]
meta=json.loads((p/'metadata.json').read_text())
def parse(path):
    raw=path.read_text(); lines=raw.splitlines(); accepted=lines[0]=='LOAD\tOK'
    msgs=[x.split('\t')[1:] for x in lines if x.startswith('MSG\t')]
    returns=[x.split('\t')[1:] for x in lines if x.startswith('RETURN\t')]
    return {'accepted':accepted,'messages':msgs,'returns':returns,'load':lines[0]}
def expected(m,tx,phase):
    added=m['added']
    positive_original=tx in ['both','reverse','original']
    positive_added=tx in ['added','both','reverse'] and added
    count=int(positive_original)+int(bool(positive_added))
    names=(['ARGS_GET:seed'] if positive_original else [])+(['ARGS_GET:'+m['key']] if positive_added else [])
    last=names[-1] if names else 'none'; trace='empty'+''.join('/'+s for s in names)
    public=m.get('public',False)
    if public:trace=''.join('/'+s for s in names)
    witness=f'{count}|{last}|{trace}'
    fields=[]
    def add(id,msg,data=''):fields.append([str(id),msg,data])
    add(82400 if public else 83500,'method-control')
    if count:add(82401 if public else 83502,m['label'],witness)
    if public:
        if count:
            for ph in range(1,phase+1):add(82401+ph,f'witness-{ph}',witness)
    else:
        add(83503,'header-witness',witness)
        if phase>=2:add(83504,'body-witness',witness)
    return [[tx,str(phase),str(i),*v] for i,v in enumerate(fields)]
report={}; allok=True
for name,m in meta.items():
    native=parse(p/'raw'/label/f'{name}.native.tsv');rust=parse(p/'raw'/label/f'{name}.rust.tsv')
    assertions={}
    for engine,observed in [('native',native),('rust',rust)]:
        if observed['accepted'] and m['added'] is not None:
            exp=[]
            for tx in ['added','miss','both','reverse','original','fresh']:
                for phase in range(1,6):exp+=expected(m,tx,phase)
            assertions[engine]=observed['messages']==exp
            assertions[engine+'_phase_returns']=len(observed['returns'])==30 and all(x[2]==('1' if engine=='native' else 'Ok(Continue)') for x in observed['returns'])
            if observed['messages']!=exp:
                first=next(((a,b) for a,b in zip(observed['messages'],exp) if a!=b),None)
                assertions[engine+'_first_difference']=first
            allok &= assertions[engine] and assertions[engine+'_phase_returns']
    same_load=native['accepted']==rust['accepted']
    same_msg=native['messages']==rust['messages'] if native['accepted'] and rust['accepted'] else None
    report[name]={'native':native,'rust':rust,'load_agrees':same_load,'ordered_messages_agree':same_msg,'assertions':assertions}
(p/f'comparison-{label}.json').write_text(json.dumps(report,indent=2)+'\n')
summary={'configurations':len(meta),'native_accepted':sum(v['native']['accepted'] for v in report.values()),'rust_accepted':sum(v['rust']['accepted'] for v in report.values()),'common_accepted':sum(v['native']['accepted'] and v['rust']['accepted'] for v in report.values()),'load_disagreements':[k for k,v in report.items() if not v['load_agrees']],'message_disagreements':[k for k,v in report.items() if v['ordered_messages_agree'] is False],'expected_assertions_pass':allok}
(p/f'summary-{label}.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
