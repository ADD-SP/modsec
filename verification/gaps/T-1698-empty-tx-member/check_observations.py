from pathlib import Path
p=Path(__file__).parent/'raw'
for name in ['action-empty','action-named','conditional-empty','conditional-named','action-no-assignment','minimal-empty','public-7764104556-empty']:
 text=(p/f'{name}.stdout').read_text()
 assert 'load=-1' not in text
 txs=text.split('transaction=')[1:]
 assert len(txs)==3
 for i,t in enumerate(txs):
  assert 'processURI=1\nprocessRequestHeaders=1\n' in t
  assert 'readback fresh key="" present=0 value="" count=0' in t
  assert 'readback fresh key="fruit" present=0 value="" count=0' in t
  assert 'readback fresh key="seed" present=0 value="" count=0' in t
  assert 'readback after-request-headers key="" present=0 value="" count=0' in t
  if name=='public-7764104556-empty':
   assert 'message order=1 id=916980 msg="candidate" data=""' in t
   assert 'message order=2 id=916981 msg="continued" data=""' in t
   continue
  hit=not name.startswith('conditional') or i==1
  assert ('msg="apple-assignment"' in t)==(hit and name!='action-no-assignment')
  assert 'id=9101 msg="pear-before"' in t and 'id=9104 msg="plum-after"' in t
  named=name.endswith('named') and hit
  expected_count='peach-count-two' if named else ('peach-count-zero' if name=='minimal-empty' else 'peach-count-one')
  assert f'msg="{expected_count}"' in t
  assert ('msg="apple-value-visible"' in t)==named
  assert ('msg="apple-named-visible"' in t)==named
 print(f'{name}: load, all 3 transactions, continuation, ordered messages/count/readbacks PASS')
