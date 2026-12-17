"""Fresh isolated public-API garden cases; no network or external inputs."""
from pathlib import Path
import subprocess
root = Path(__file__).resolve().parent
rules = str(root / 'garden.conf')
query = '/garden?garden_pear=1&GARDEN_Plum=2&garden_pear=3'
parts = b'--garden\r\nContent-Disposition: form-data; name="garden_rose"\r\n\r\n4\r\n--garden\r\nContent-Disposition: form-data; name="GARDEN_Lily"\r\n\r\n5\r\n--garden--\r\n'.decode()
cases = [
 ('query', query, 'application/x-www-form-urlencoded', ''),
 ('form', query, 'application/x-www-form-urlencoded', 'garden_rose=4&GARDEN_Lily=5'),
 ('multipart', query, 'multipart/form-data; boundary=garden', parts),
 ('reverse', '/garden?GARDEN_Plum=1&garden_pear=2', 'application/x-www-form-urlencoded', 'GARDEN_Lily=5&garden_rose=4'),
 ('shared-group', query, 'application/x-www-form-urlencoded', 'garden_pear=4'),
 ('absent', '/garden?flower=1', 'application/x-www-form-urlencoded', 'petal=2'),
]
for label, uri, content_type, body in cases:
 for endpoint, client in [('native', '/tmp/t2562-native'), ('rust', 'target/debug/examples/t2562_pair')]:
  result = subprocess.run([client, rules, uri, content_type, body], capture_output=True, text=True, check=True)
  (root / f'{endpoint}-{label}.txt').write_text(result.stdout)
  if result.stderr:
   (root / f'{endpoint}-{label}.stderr.txt').write_text(result.stderr)
 native = [x for x in (root / f'native-{label}.txt').read_text().splitlines() if x.startswith('event=')]
 rust = [x for x in (root / f'rust-{label}.txt').read_text().splitlines() if x.startswith('event=')]
 print(label, 'equal' if native == rust else 'DIFFERENT')
 if native != rust:
  print('native', native)
  print('rust', rust)
