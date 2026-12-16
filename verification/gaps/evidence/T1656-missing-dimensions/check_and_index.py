from pathlib import Path
import json
p=Path(__file__).resolve().parent
r=json.loads((p/'normalized.json').read_text())
known={f'S1656-action-{o}-matched-colon.conf' for o in ['first','last']}
assert len(r)==70
assert sum(x['native']['load']=='accepted' for x in r.values())==50
assert all(x['after']['load']==x['native']['load'] for x in r.values())
assert {k for k,x in r.items() if not x['after']['matches_native']}==known
assert sum(x['before']['load']!=x['native']['load'] for x in r.values())==14
n=0
values={'msg-only':'start','logdata-only':'start','msg-logdata':'start','simple-msg':'lychee','simple-logdata':'lychee','simple-both':'lychee','whole-simple':'lychee','rhs-simple':"'lychee'",'literal-colon':'lychee:guava','macro-simple':'lychee/guava','macro-colon':'lychee:guava','matched-colon':':' }
for k,x in r.items():
 for side in ['native','before','after']:
  y=x[side]
  if y['load']=='rejected':
   assert not y['cases'];continue
  assert list(y['cases'])==['hit','miss','fresh']
  assert y['cases']['hit']==y['cases']['fresh']
  if 'original' in k:continue
  typ,order,kind=k.removeprefix('S1656-').removesuffix('.conf').split('-',2)
  for case,lines in y['cases'].items():
   if k in known and side!='native':
    assert y['phases'][case]==['transaction=Err(State(MissingVariable("MATCHED_VAR_NAME")))']
    assert 'tx=trace:start' in lines
    continue
   if y['load']!=x['native']['load']:continue # extra forms executed only by BEFORE; not comparable runtime
   want=values[kind]
   if typ=='rule' and case=='miss':want='start'
   elif typ=='rule' and kind=='matched-colon':want='REQUEST_HEADERS:X-Fruit:lychee'
   assert 'tx=trace:'+want in lines,(k,side,case,want)
   assert any(v.startswith('message=995200:readback trace=['+want+']') for v in lines),(k,side,case)
   if case!='miss' or typ=='action':
    m=next(v for v in lines if v.startswith('message=995101:'))
    msg='fruit' if kind=='logdata-only' or kind=='simple-logdata' else 'fruit=lychee'
    data='metadata' if kind=='msg-only' or kind=='simple-msg' else 'label=guava'
    assert m=='message=995101:'+msg+'|'+data,(k,side,case,m)
   n+=1
out=['# Per-control observations / 逐项控制观测','',
'Every row links one physical configuration and its three separate raw records. Values are actual `TX.trace` for hit / miss / fresh, not expected labels. Rejected loads have no transaction/readback (N/A). For original cases all five TX keys and downstream message readbacks are in linked raw data. Full phase/message/key lists are retained in normalized.json. `ERR` is a transaction error, not an admission error.',
'每行对应一份物理配置及三个原始记录；数值为命中/未命中/新事务实际 TX.trace。加载拒绝则无运行/读回（N/A）；所有 TX 键、阶段、消息保留在原始记录和 normalized.json。ERR 为事务错误，不是加载错误。','',
'| Stable ID / 稳定编号 | Native | BEFORE | AFTER | Raw native / before / after |','|---|---|---|---|---|']
for k,x in r.items():
 stem=k[:-5]
 def obs(side):
  y=x[side]
  if y['load']=='rejected':return 'reject; readback N/A'
  vals=[]
  for c,lines in y['cases'].items():
   v=next(v[len('tx=trace:'):] for v in lines if v.startswith('tx=trace:'))
   if any('transaction=Err' in v for v in y['phases'][c]):v='ERR; '+v
   vals.append(v.replace('|','\\|'))
  return 'accept; '+' / '.join(vals)
 links=' / '.join(f'[{s}](raw/{stem}.{s}.out)' for s in ['native','before','after'])
 out.append('| ['+stem+'](fixtures/'+k+') | '+' | '.join(obs(s) for s in ['native','before','after'])+' | '+links+' |')
(p/'CONTROL-OBSERVATIONS.md').write_text('\n'.join(out)+'\n')
print('PASS: 70 admissions; three-case isolation; known two runtime differences preserved; explicit expected readback/message checks:',n)
