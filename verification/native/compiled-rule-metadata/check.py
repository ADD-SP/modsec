from pathlib import Path
p=Path(__file__).resolve().parent
accepted=['explicit','absent','zero','one_phase_before','one_phase_after','two_phases','override','only_other_phase']
for name in accepted:
 s=(p/(name+'.out')).read_text()
 assert 'LOAD -1' not in s,name
 for tx in (1,2):
  assert f'TX {tx} fresh count=0' in s,name
  assert f'TX {tx} headers count=1' in s,name
  assert f'TX {tx} body count={2 if name=="two_phases" else 1}' in s,name
 assert s.count('HEADERS 1')==2 and s.count('BODY 1')==2,name
 assert s.count('REC ')==(6 if name=='two_phases' else 4),name
for name in ['default_maturity','default_accuracy']:
 s=(p/(name+'.out')).read_text()
 assert 'LOAD -1' in s and 'not suitable' in s and 'TX ' not in s,name
print('PASS: 8 accepted fixtures, 2 rejected default metadata controls; each accepted reused in 2 fresh transactions, all phase return/count controls.')
