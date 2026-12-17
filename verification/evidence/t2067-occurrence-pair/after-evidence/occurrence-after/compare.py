import pathlib, json, collections, re
base=pathlib.Path(__file__).resolve().parent
out=base/'out'
kinds=['actions','chain','distinct','anonymous']
mismatches=[]
total=transactions=0
expected_origins={
 'grapefruit':('actions-a.conf',4),'nectarine':('actions-b.conf',3),'quince':None,
 'persimmon':('chain-a.conf',4),'tangerine':('chain-b.conf',2),
 'gooseberry':('anonymous.conf',4)}
expected_counts={'actions':4,'chain':3,'distinct':5,'anonymous':4}
def read(side,kind):
    return [s.split('\t') for s in (out/f'{side}-{kind}.tsv').read_text().splitlines()]
for kind in kinds:
    n,r=read('native',kind),read('rust',kind)
    nm=[x for x in n if x[0]=='MSG']; rm=[x for x in r if x[0]=='MSG']
    ni=[x for x in n if x[0]=='INPUT']; ri=[x for x in r if x[0]=='INPUT']
    assert ni==ri and len(ni)==8
    transactions+=len(ni)
    assert len(nm)==len(rm)
    assert [x for x in n if x[0]=='TAGS']==[x for x in r if x[0]=='TAGS']
    assert len([x for x in n if x[0]=='PHASE' and x[-1]=='1'])==40
    assert len([x for x in r if x[0]=='PHASE' and x[-1]=='Ok(Continue)'])==40
    decls=[x for x in r if x[0]=='DECL']
    assert len(decls)==expected_counts[kind]*2
    assert len([x for x in r if x[0]=='STABLE' and x[-1]=='OK'])==2
    assert ['MEMORY','OK'] in r
    for a,b in zip(nm,rm):
        assert a[:-1]==b[:-1],(kind,a,b)
        total+=1
        if a[-1]!=b[-1]: mismatches.append(dict(kind=kind,key=a[1:4],label=a[5],native=a[-1],rust=b[-1]))
    for tx in ni:
        g,t=tx[1:3]
        labels=[x[5] for x in nm if x[1:3]==[g,t]]
        positive=t in ['0','3']
        sequences={
            'actions':['grapefruit','nectarine']+([] if t=='1' else ['kumquat'])+['quince'],
            'chain':['persimmon','tangerine','quince'] if positive else ['tangerine'],
            'distinct':['kumquat','elderberry','mulberry','damson'] if positive else ['elderberry','damson'],
            'anonymous':['gooseberry']+([] if t=='1' else ['kumquat'])+['currant']}
        assert labels==sequences[kind],(kind,g,t,labels)
    # Explicit static association expectations include declarations which emitted no message.
    static={
      'actions':[('actions-a.conf',4,'grapefruit',1),('actions-b.conf',3,'nectarine',1),('actions-b.conf',4,'quince',1),('actions-b.conf',5,'kumquat',1)],
      'chain':[('chain-a.conf',4,'persimmon',2),('chain-b.conf',2,'tangerine',1),('chain-b.conf',3,'quince',1)],
      'distinct':[('distinct.conf',3,'kumquat',2),('distinct.conf',5,'mulberry',1),('distinct.conf',6,'elderberry',1),('distinct.conf',7,None,1),('distinct.conf',8,'damson',1)],
      'anonymous':[('anonymous.conf',4,'gooseberry',1),('anonymous.conf',5,None,1),('anonymous.conf',6,'kumquat',1),('anonymous.conf',7,'currant',1)]}
    for g in ['0','1']:
        ds=[x for x in decls if x[1]==g]
        for d,(file,line,label,count) in zip(ds,static[kind]):
            assert d[4]==('None' if label is None else f'Some("{label}")'),d
            assert d[5]==str(count),d
            assert f'path: "{base/file}", line: {line}' in d[6],d
for side in ['native','rust']:
    assert any(x[:3]==['LOAD','0','ERR'] for x in read(side,'invalid'))
assert transactions==32 and total==92
summary={'transactions':transactions,'messages_per_side':total,'origin_differences':len(mismatches),
 'differences_by_label':dict(collections.Counter(x['label'] for x in mismatches)),
 'mismatches':mismatches}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:v for k,v in summary.items() if k!='mismatches'}))
