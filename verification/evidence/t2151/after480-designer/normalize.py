#!/usr/bin/env python3
import pathlib,json,re
r=pathlib.Path(__file__).resolve().parent
records={}
for f in sorted((r/'records').glob('*.txt')):
 if not re.match(r'(reference|before|after|afterf0|afteree|aftere62|after480)-',f.name):continue
 lines=f.read_text().splitlines()
 if not lines or not lines[0].startswith('LOAD '):continue
 result={'load':lines[0][5:],'transactions':[]}
 for line in lines[1:]:
  if line.startswith('ERROR '):result['error']=line[6:]
  elif line.startswith('TX '):
   good=line.endswith('URI 1 HEADERS 1') or line.endswith('HEADERS Ok(Continue)')
   parts=line.split();tx={'index':int(parts[1]),'method':parts[2],'uri':parts[3],'headers':'continue' if good else line.split('HEADERS ',1)[1],'messages':[]};result['transactions'].append(tx)
  elif line.startswith('MSG '):
   msg,data=line[4:].split(' DATA ',1);tx['messages'].append({'message':msg,'data':data})
 records[f.stem]=result
(r/'records/normalized.json').write_text(json.dumps(records,indent=2)+'\n')
rows=['case\treference_load\tbefore_load\tbefore_observable_equal']
for f in sorted((r/'rules').glob('*.conf')):
 n=f.stem;ref=records['reference-'+n];before=records['before-'+n]
 # Error text is diagnostic only: load rejection compared without wording.
 def observable(x):return {k:v for k,v in x.items() if k!='error'}
 rows.append(f"{n}\t{ref['load']}\t{before['load']}\t{observable(ref)==observable(before)}")
(r/'records/comparison-before.tsv').write_text('\n'.join(rows)+'\n')
# Assertions are client/evidence checks, not a claim of product compatibility.
checks=[]
def check(name,condition):
 checks.append({'assertion':name,'pass':condition});assert condition,name
def msgs(case,tx):return records['reference-'+case]['transactions'][tx]['messages']
def value(case,tx,msg):return next(m['data'] for m in msgs(case,tx) if m['message']==msg)
check('positive control equal',observable(records['reference-core-positive-control'])==observable(records['before-core-positive-control']))
check('reference missing argument rejects',records['reference-grammar-missing']['load']=='REJECT')
check('reference quoted empty rejects',records['reference-grammar-empty']['load']=='REJECT')
check('before setrsc unsupported',all(v['load']=='REJECT' for k,v in records.items() if k.startswith('before-') and k not in ['before-control-unbound','before-core-unbound','before-core-positive-control']))
check('reference next statement reads pear',value('core-separate-apple',0,'later-fruit')=='pear')
check('reference first bind initially empty',value('core-separate-apple',0,'bound-fruit')=='')
check('reference rebound fresh transaction persists pear',value('core-separate-apple',1,'bound-fruit')=='pear')
check('reference quince separate key initially empty',value('core-separate-rebind',0,'quince-fruit')=='')
check('reference apple restored pear',value('core-separate-rebind',0,'apple-return-fruit')=='pear')
check('reference quince restored plum',value('core-separate-rebind',0,'quince-return-fruit')=='plum')
check('reference TX label chooses separate binding',value('core-separate-tx',0,'quince-fruit')=='' and value('core-separate-tx',0,'apple-return-fruit')=='pear')
check('reference same-rule logdata precedes rebind',value('core-deferred-write',0,'switch-write')=='plum')
check('reference same-rule write hits old binding',value('core-deferred-write',0,'quince-read')=='' and value('core-deferred-write',0,'apple-read')=='plum')
check('reference conditional action sees earlier binding',value('core-separate-condition',0,'predicate-pear')=='pear' and value('core-separate-condition',0,'after-condition-fruit')=='')
check('reference fresh unbound does not inherit previous binding',value('core-fresh-control',2,'before-write-fruit')=='' and value('core-fresh-control',2,'after-write-fruit')=='')
(r/'records/assertions-before.json').write_text(json.dumps(checks,indent=2)+'\n')
print(f'{len(records)} observations normalized; {len(checks)} assertions passed')
