from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent
endpoint=sys.argv[1] if len(sys.argv)>1 else 'before'
summary=[]
for fixture in sorted((p/'fixtures').glob('*.conf')):
 n=fixture.stem
 def parse(kind):
  raw=(p/'raw'/f'{kind}-{n}.tsv').read_text();status='OK' if 'LOAD\tOK' in raw else 'ERR' if 'LOAD\tERR' in raw else 'UNKNOWN'
  msgs=[x.split('\t')[1:] for x in raw.splitlines() if x.startswith('MSG\t')]
  returns=[x.split('\t')[1:] for x in raw.splitlines() if x.startswith('RETURN\t')]
  return {'load':status,'messages':msgs,'returns':returns}
 a,b=parse(endpoint),parse('native')
 (p/'raw'/f'normalized-{endpoint}-{n}.json').write_text(json.dumps({'rust':a,'native':b},indent=2)+'\n')
 paired=a['load']==b['load']=='OK'
 agree=sum([x for x in a['messages'] if x[:2]==[tx,str(phase)]]==[x for x in b['messages'] if x[:2]==[tx,str(phase)]] for tx in ['added','original','both','miss','empty','altered_value','wrong_method','fresh'] for phase in [1,2]) if paired else None
 summary.append({'fixture':n,'rust_load':a['load'],'native_load':b['load'],'ordered_snapshots_agree':agree,'snapshots_compared':16 if paired else 0})
(p/f'comparison-{endpoint}.json').write_text(json.dumps(summary,indent=2)+'\n')
for row in summary: print(row)
