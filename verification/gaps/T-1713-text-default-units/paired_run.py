#!/usr/bin/env python3
import pathlib, subprocess, os
p=pathlib.Path(__file__).resolve().parent
os.chdir(p)
r=p/'rust-raw';r.mkdir(exist_ok=True)
# Extra supported-vector cases; component bytes remain identical to original fixtures.
for name,first,second in [('lower_trim','lower','trim'),('trim_lower','trim','lower'),('lower_lower','lower','lower')]:
    one=b''.join((p/'fixtures'/f'{x}.conf').read_bytes() for x in ['engine','before',first,'between'])
    two=b''.join((p/'fixtures'/f'{x}.conf').read_bytes() for x in [second,'after'])
    for suffix,data in [('unit1',one),('unit2',two)]: (p/'fixtures'/f'{name}_{suffix}.conf').write_bytes(data)
    (p/'fixtures'/f'combined_{name}.conf').write_bytes(one+two)
cases=[]
for name,first,second in [('lower_hex','lower','hex'),('hex_lower','hex','lower'),('hex_hex','hex','hex'),('trim_hex','trim','hex'),('hex_trim','hex','trim'),('lower_reset_hex','lower','reset_hex'),('lower_trim','lower','trim'),('trim_lower','trim','lower'),('lower_lower','lower','lower')]:
 for origin in ['shared','path']:
  for kind,files in [('many',['engine','before',first,'between',second,'after']),('two',[name+'_unit1',name+'_unit2']),('combined',['combined_'+name])]:
   cases.append((f'{name}_{origin}_{kind}',origin,'hit',files))
for single in ['none','lower','hex','trim']:
 cases.append(('single_'+single,'shared','hit',['engine','before']+([] if single=='none' else [single])+['between','after']))
cases += [('invalid','shared','hit',['engine','before','lower','between','invalid','after']),('rule_hex','shared','hit',['lower_hex_unit1','lower_hex_unit2','rule_hex']),('all_miss','shared','miss',['lower_hex_unit1','lower_hex_unit2'])]
# New native data only. Existing 43 controls are reused without rerunning.
native_runs=0
for name,origin,input_,files in cases:
 if not (p/'raw'/f'{name}.txt').exists():
  native_runs+=1
  with open(p/'raw'/f'{name}.txt','w') as out:subprocess.run([os.environ.get('FRUIT_NATIVE','/tmp/fruit-native-extra'),origin,input_,*[f'fixtures/{f}.conf' for f in files]],stdout=out,check=True)
 for revision,apis in [('old',['method','sources','load']),('new',['method','sources','load','composed'])]:
  for api in apis:
   cmd=[os.environ.get('FRUIT_'+revision.upper(), f'/tmp/fruit-target-{revision}/debug/examples/fruit_measure'),api,origin,input_,*[f'fixtures/{f}.conf' for f in files]]
   with open(r/f'{revision}_{api}_{name}.txt','w') as out:subprocess.run(cmd,stdout=out,check=True)
print(f'{len(cases)} cases; {len(cases)*7} Rust loads; {native_runs} native runs, {len(cases)-native_runs} raw controls reused')
