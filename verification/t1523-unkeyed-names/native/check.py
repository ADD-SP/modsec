from pathlib import Path
cases={};case=None
for line in Path('native.stdout').read_text().splitlines():
 if line.startswith('CASE\t'):case=line.split('\t')[1];cases[case]={}
 if line.startswith('MESSAGE\t'):
  _,rid,msg,data=line.split('\t');assert msg==data;cases[case][int(rid)]=msg
expected={'pair':'fruit-pear','pair-reverse':'Fruit-Pear','duplicate':'Fruit-Pear','reverse':'Fruit-Pear','lower-first':'Fruit-Pear','upper-lower':'fruit-pear','unique':'Fruit-Pear','fresh':'Fruit-Plum','empty-value':'Fruit-Pear'}
for case,spelling in expected.items():
 for base,group in [(71130,'REQUEST'),(71330,'RESPONSE')]:
  name=f'{group}_HEADERS_NAMES:{spelling}'
  assert cases[case][base]==f'direct=[{name}]/[{spelling}]'
  assert cases[case][base+1]==f'later=[{name}]/[{spelling}]'
  assert cases[case][base+10]==f'direct=[{name}]/[{spelling.lower()}]'
  assert cases[case][base+11]==f'later=[{name}]/[{spelling.lower()}]'
for base in [71130,71330]:
 assert base not in cases['empty']
 assert cases['empty'][base+1]=='later=[]/[]'
 assert cases['empty'][base+20]=='simple=[]'
assert len(cases)==10
print('PASS: ten measured native cases; msg/data identical; direct none/lowercase and later TX assertions; empty headers')
