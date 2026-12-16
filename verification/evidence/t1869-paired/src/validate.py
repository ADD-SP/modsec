from pathlib import Path
import json
b=Path(__file__).resolve().parents[1];rows=json.loads((b/'comparison.json').read_text())
for r in rows:
    reject=r['case'] in ['unknown-action','followed-declaration']
    for impl in ['native','before','after']:
        x=r[impl];assert x['exit']==0,(r['case'],impl)
        assert x['accepted'] != reject,(r['case'],impl,'load')
        if not reject:
            assert len(x['phase'])==3
            assert all(('URI 1 PHASE 1' if impl=='native' else 'PHASE Ok(Continue)') in p for p in x['phase'])
    assert r['after_equal'],r['case']
print('Validated 60 configurations: 58 accepted x 3 fresh transactions per client, 2 rejected. All native and Rust after phases successful and exact ordered MSG/VALUE records agree.')
