from pathlib import Path
import json
p=Path(__file__).resolve().parent
out={}; total=old=messages=0
for f in sorted(p.glob('*.native.raw')):
 c=f.name[:-11]
 def rows(s,prefix): return [x for x in (p/(c+s)).read_text().splitlines() if x.startswith(prefix)]
 n=rows('.native.raw','MESSAGE\t'); b=rows('.rust.raw','MESSAGE\t'); a=rows('.after.raw','MESSAGE\t')
 assert len(n)==len(b)==len(a),(c,len(n),len(b),len(a))
 nd=[{'native':x,'after':y} for x,y in zip(n,a) if x!=y]
 od=[{'native':x,'before':y} for x,y in zip(n,b) if x!=y]
 host_before=rows('.rust.raw','HOST_TX\t'); host_after=rows('.after.raw','HOST_TX\t')
 assert host_before==host_after,('host TX changed',c)
 np=rows('.native.raw','PHASE\t'); ap=rows('.after.raw','PHASE\t')
 assert len(np)==len(ap)
 assert all(x.split('\t')[1]==y.split('\t')[1] and x.split('\t')[2:]==['1']*4 and y.split('\t')[2:]==['Continue']*2 for x,y in zip(np,ap))
 assert rows('.after.raw','LOAD\t')==['LOAD\taccepted']
 out[c]={'transactions':len(ap),'message_rows':len(n),'before_differences':len(od),'after_differences':nd,'host_tx_identical_to_before':True,'phase_continue':True}
 total+=len(ap);old+=len(od);messages+=len(n)
 print(c,json.dumps(out[c]))
print('TOTAL',total,'MESSAGE_ROWS',messages,'BEFORE_DIFFERENCES',old,'AFTER_DIFFERENCES',sum(len(x['after_differences']) for x in out.values()))
p.joinpath('after-comparison.json').write_text(json.dumps(out,indent=2)+'\n')
