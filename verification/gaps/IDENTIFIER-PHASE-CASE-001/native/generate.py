from pathlib import Path
base=Path(__file__).resolve().parent/'fixtures'
base.mkdir(exist_ok=True)
def statement(form, ik, pk):
    actions=f"{ik}:{93101 if form=='rule' else 93102},{pk}:2,pass,log,msg:'{'Apple' if form=='rule' else 'Plum'}-ID-PHASE',logdata:'{'Pear' if form=='rule' else 'Peach'}-iD-pHaSe'"
    return (f'SecRule REQUEST_METHOD "@streq POST" "{actions}"' if form=='rule' else f'SecAction "{actions}"')+'\n'
for name,ik,pk in [('lower','id','phase'),('mixed','iD','pHaSe'),('upper','ID','PHASE'),('id-only','iD','phase'),('phase-only','id','pHaSe')]:
    (base/(name+'.conf')).write_text('SecRuleEngine On\n'+statement('rule',ik,pk)+statement('action',ik,pk))
for form in ['rule','action']:
    for name,ik,pk in [('unknown-id','IDENTIFIER','phase'),('unknown-phase','id','PHASEX')]:
        (base/(form+'-'+name+'.conf')).write_text('SecRuleEngine On\n'+statement(form,ik,pk))

(base/'mixed-phase1.conf').write_text((base/'mixed.conf').read_text().replace(':2,',':1,'))
(base/'ordered-A.conf').write_text('SecRuleEngine On\n'+statement('rule','iD','pHaSe').replace('93101','93111').replace(':2,',':1,'))
(base/'ordered-B.conf').write_text(statement('action','Id','PhAsE').replace('93102','93112').replace(':2,',':1,'))
for form in ['rule','action']:
    (base/(form+'-unknown-identity.conf')).write_text('SecRuleEngine On\n'+statement(form,'IDENTITY','phase'))
