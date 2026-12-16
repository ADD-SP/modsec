from pathlib import Path
root=Path(__file__).resolve().parent
import json
labels=json.loads((root/'labels.json').read_text())
rows=[]
for f in sorted((root/'fixtures').glob('*.conf')):
 encoding,ending,kind=f.stem.split('-')
 label=labels[encoding].encode('utf-8')
 newline={'lf':b'\n','crlf':b'\r\n'}[ending]
 expected=[(98641,label+(b'"' if kind in ['eof','newline'] else b'')+(newline if kind=='newline' else b''))]
 if kind=='following': expected.append((98642,b'next-pear'))
 for mode in ['memory','file']:
  lines=(root/'raw'/f'{f.name}.{mode}.stdout').read_text().splitlines()
  assert 'config_hex='+f.read_bytes().hex() in lines
  assert 'load='+str(len(expected)) in lines, lines
  assert 'error_hex=' in lines
  transactions=[]
  for line in lines:
   if line.startswith('tx='):
    fields=dict(kv.split('=',1) for kv in line.split())
    assert fields['uri']==fields['headers']=='1'
    assert fields['intervention']==fields['disruptive']=='0' and fields['status']=='200'
    assert int(fields['messages'])==(0 if fields['method']=='POST' else len(expected))
    transactions.append([])
   elif line.startswith('message='):
    fields=dict(kv.split('=',1) for kv in line.split())
    assert fields['data_hex']=='' and fields['phase']=='1'
    assert int(fields['message'])==len(transactions[-1])
    transactions[-1].append((int(fields['id']),bytes.fromhex(fields['msg_hex'])))
  assert transactions==[expected,[],expected], transactions
  rows.append(f'{f.name}\t{mode}\t'+','.join(f'{id}:{msg.hex()}' for id,msg in expected))
(root/'summary.tsv').write_text('fixture\tmode\tordered_GET_id:msghex\n'+'\n'.join(rows)+'\n')
print(f'PASS {len(rows)} processes, {len(rows)*3} fresh transactions; exact ordered msg/data and stage/intervention checks')
