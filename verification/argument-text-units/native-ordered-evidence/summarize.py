#!/usr/bin/env python3
"""Extract actual retained message IDs from preserved raw native output."""
from pathlib import Path
import re
root = Path(__file__).resolve().parent
rows = ['case\texit\tload_returns\ttx0_ids\ttx1_ids\ttx2_ids']
for f in sorted((root / 'raw').glob('*.stdout')):
    if f.name == 'build.stdout':
        continue
    text = f.read_text()
    txs = [[], [], []]
    current = None
    for line in text.splitlines():
        m = re.match(r'tx=(\d+)', line)
        if m:
            current = int(m[1])
        m = re.match(r'  id=(\d+)', line)
        if m and current is not None:
            txs[current].append(m[1])
    returns = re.findall(r'^load=.*? rc=(-?\d+)', text, re.M)
    rows.append('\t'.join([f.stem, f.with_suffix('.status').read_text().strip(), ','.join(returns)] + [','.join(t) or '-' for t in txs]))
(root / 'observations.tsv').write_text('\n'.join(rows) + '\n')
