"""Offline replay of published reductions; raw stdout/stderr are never normalized."""
import argparse
import json
import pathlib
import subprocess

p = argparse.ArgumentParser()
p.add_argument('--native', required=True)
p.add_argument('--rust', required=True)
p.add_argument('--out', required=True)
a = p.parse_args()
root = pathlib.Path(__file__).resolve().parent
out = pathlib.Path(a.out)
out.mkdir(parents=True, exist_ok=False)
rows = json.loads((root / 'before/results.json').read_text())
# Distinguishing occurrence-order/empty controls chosen by the repairing author.
for name, uri in [
    ('own-literal-order', '/grove?extra=Plum&EXTRA=Fig&extra=Pear'),
    ('own-literal-interleaved', '/grove?extra=Plum&bed_a=Pear&EXTRA=Fig&extra=Quince'),
    ('own-literal-empty', '/grove?EXTRA=&extra=Plum'),
]:
    rows.append({'name': name, 'config': 'reduced-identity-case-order', 'uri': uri, 'body': ''})
results = []
for row in rows:
    n = row['name']
    streams = {}
    exits = {}
    commands = []
    for side, binary in [('native', a.native), ('rust', a.rust)]:
        cmd = [binary, str(root / (row.get('config', n) + '.conf')), row['uri'], row['body']]
        commands.append(cmd)
        r = subprocess.run(cmd, capture_output=True, check=False)
        streams[side] = r.stdout
        exits[side] = r.returncode
        (out / (n + '.' + side + '.out')).write_bytes(r.stdout)
        (out / (n + '.' + side + '.err')).write_bytes(r.stderr)
    equal = streams['native'] == streams['rust'] and all(x == 0 for x in exits.values())
    results.append({'name': n, 'uri': row['uri'], 'body': row['body'], 'commands': commands,
                    'exits': exits, 'equal': equal})
    print(n, 'equal' if equal else 'DIFFERENT')
(out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
