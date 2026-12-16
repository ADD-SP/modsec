from pathlib import Path
import csv, collections
p=Path(__file__).parent
cases=list(csv.DictReader((p/'cases.tsv').open(),delimiter='\t'))
out=['input\tphase\trule_id\ttarget\trule_phase\tcount_operand\tmode\tmessages\ttx_counter']
snapshots={}; label=phase=None
for line in (p/'native.stdout').read_text().splitlines():
 fields=line.split('\t')
 if fields[0]=='INPUT': label=fields[1]
 elif fields[0]=='SNAPSHOT':
  phase=fields[1]; snapshots[label,phase]={'messages':collections.Counter(),'tx':{}}
 elif fields[0]=='MESSAGE': snapshots[label,phase]['messages'][fields[1]]+=1
 elif fields[0]=='TX': snapshots[label,phase]['tx'][fields[1]]=fields[2]
for (label,phase),snap in snapshots.items():
 for c in cases:
  out.append('\t'.join([label,phase,c['rule_id'],c['target'],c['phase'],c['count'],c['mode'],str(snap['messages'][c['rule_id']]),snap['tx'][c['key']]]))
(p/'summary.tsv').write_text('\n'.join(out)+'\n')
for label in ['zero','single','duplicate','fresh-zero']:
 print(label)
 for c in cases:
  count={'zero':'0','single':'1','duplicate':'2','fresh-zero':'0'}[label]
  if c['count']==count and (c['target'],c['phase'])==('ARGS_GET','1'):
   snap=snapshots[label,'logging']
   print(c['mode'],snap['messages'][c['rule_id']],snap['tx'][c['key']])
