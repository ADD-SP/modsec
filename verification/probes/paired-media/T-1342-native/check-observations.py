from pathlib import Path
p=Path(__file__).resolve().parent
checks=0
for action in ['Reject','ProcessPartial']:
 for mode in ['each','defer-p4','defer-p5']:
  text=p.joinpath(f'{action}.{mode}.stdout').read_text()
  cases=text.split('case=')[1:]
  assert len(cases)==6
  for case in cases:
   selected=case.startswith('text/plain-')
   n=int(case.split('host_len=')[1].split()[0])
   original={4:'pear',5:'peach',6:'banana'}[n]
   retained=original if selected and n<=5 else ('banan' if selected and action=='ProcessPartial' else '')
   expected_rc=0 if selected and n==6 and action=='ProcessPartial' else 1
   assert f'stage=append rc={expected_rc} managed_len={len(retained)} managed="{retained}"' in case
   assert f'stage=p4 rc=1 managed_len={len(retained)} managed="{retained}"' in case
   assert f'stage=p5 rc=1 managed_len={len(retained)} managed="{retained}"' in case
   assert ('marker id=981401' in case)==selected
   assert f'host_after="{original}"' in case
   reject=selected and n==6 and action=='Reject' and mode=='each'
   assert ('active=1 status=403 disruptive=1' in case)==reject
   assert 'poll=repeat active=1' not in case
   checks+=1
for mode in ['each','defer-p4','defer-p5']:
 text=p.joinpath(f'minimized-Reject.{mode}.stdout').read_text()
 label={'each':'append','defer-p4':'p4','defer-p5':'p5'}[mode]
 assert f'poll={label} active=1 status=403 disruptive=1' in text
 assert 'poll=repeat active=1' not in text
 checks+=1
for action in ['Reject','ProcessPartial']:
 text=p.joinpath(f'{action}.isolation.stdout').read_text().split('case=after')[1]
 assert 'stage=append rc=1 managed_len=5 managed="peach"' in text
 assert 'active=1' not in text
 checks+=1
print(f'PASS: {checks} synthetic transaction observations match report; not independent engine verification')
