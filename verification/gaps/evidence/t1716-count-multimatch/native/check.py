from pathlib import Path
import csv
p=Path(__file__).parent
cases={c['rule_id']:c for c in csv.DictReader((p/'cases.tsv').open(),delimiter='\t')}
n=0
for row in csv.DictReader((p/'summary.tsv').open(),delimiter='\t'):
 c=cases[row['rule_id']]
 input_count={'zero':0,'single':1,'duplicate':2,'fresh-zero':0}[row['input']]
 phase2_pending=c['target']=='ARGS_POST' and c['phase']=='2' and row['phase']=='request-headers'
 if phase2_pending:
  assert row['messages']=='0' and row['tx_counter']=='<absent>',row
  n+=1; continue
 actual=0 if c['target']=='ARGS_POST' and c['phase']=='1' else input_count
 same=actual==int(c['count'])
 mode=c['mode']
 expected=0 if not same or mode in ['miss','off-original','off-intermediate'] else (3 if mode=='repeat' else 1)
 assert int(row['messages'])==expected,row
 assert row['tx_counter']==str(expected),row
 n+=1
for f in ['native.stdout','minimal.stdout','repeated-minimal.stdout']:
 for line in (p/f).read_text().splitlines():
  if line.startswith('RETURN\t'): assert line.rsplit('\t',1)[1]=='1',(f,line)
print(f'PASS {n} matrix snapshot rows plus all public host returns in three runs')
