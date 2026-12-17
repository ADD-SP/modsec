from pathlib import Path
import json,sys
root=Path(__file__).parent
stage=sys.argv[1] if len(sys.argv)>1 else 'before'
def records(name):
 d={}
 for line in (root/name).read_text().splitlines():
  f=line.split('\t')
  if f[0]=='MESSAGE':d.setdefault(tuple(f[1:3]),[]).append(f[3:])
 return d
r=records(f'rust-{stage}.raw');n=records('native.raw')
checks=[]
def check(label,value):
 checks.append({'assertion':label,'passed':bool(value)})
for source,data in [('rust',r),('native',n)]:
 raw=(root/(f'rust-{stage}.raw' if source=='rust' else 'native.raw')).read_text().splitlines()
 loads=[x for x in raw if x.startswith('LOAD\t')]
 cases=[x for x in raw if x.startswith('CASE\t')]
 check(f'{source}: seven accepted loads',len(loads)==7 and all(x.endswith('\taccepted') for x in loads))
 check(f'{source}: 112 actual transactions',len(cases)==112)
 if source=='rust':
  check('rust: all five phase calls return Continue and body attach succeeds',all(all(f'{p}=Ok(Continue)' in x for p in ['p1','p2','p3','p4','p5']) and 'attach=Ok(())' in x for x in cases))
 else:
  check('native: all public phase return integers and URI/connection/attach = 1',all(all(f'{p}=1' in x for p in ['connection','uri','attach','p1','p2','p3','p4','p5']) for x in cases))
for cfg,case,total in [('minimal','public-minimal','2'),('ordinary','both','3'),('ordinary','query-dupe','2'),('ordinary','query-reverse','2'),('ordinary','form-dupe','2'),('ordinary','form-reverse','2'),('changed','changed-both','3'),('changed','changed-query-dupe','2'),('changed','changed-form-dupe','2')]:
 nm=n[cfg,case];rm=r[cfg,case]
 check(f'{cfg}/{case}: native later hits {total}',nm[1][2].split('|')[0]==total)
 expected='1' if stage=='before' else total
 check(f'{cfg}/{case}: Rust {stage} later hits {expected}',rm[1][2].split('|')[0]==expected)
 check(f'{cfg}/{case}: single retained matching message and unchanged metadata',len(rm)==len(nm) and rm[0]==nm[0])
 if cfg!='minimal':
  check(f'{cfg}/{case}: phase4 readback equals phase2 each engine',nm[2][2]==nm[1][2] and rm[2][2]==rm[1][2])
for cfg in ['no-update','absent-message']:
 check(f'{cfg}: all ordered measured messages agree',all(r[cfg,c]==n[cfg,c] for f,c in n if f==cfg))
report={'stage':stage,'passed':sum(c['passed'] for c in checks),'total':len(checks),'assertions':checks}
(root/f'assertions-{stage}.json').write_text(json.dumps(report,indent=2)+'\n')
print(f"{stage}: {report['passed']}/{report['total']} named assertions passed")
if report['passed']!=report['total']:sys.exit(1)
