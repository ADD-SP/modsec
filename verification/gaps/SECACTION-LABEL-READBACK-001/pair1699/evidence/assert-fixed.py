import json
from pathlib import Path
R=Path(__file__).resolve().parent
base=json.loads((R/'normalized.json').read_text())
for name in ['min-none','min-after','reconstructed-large-none','reconstructed-large-before','reconstructed-large-after','reconstructed-large-split']:
    raw=(R/'raw-fixed'/f'{name}.txt').read_text()
    assert 'LOAD accepted' in raw, name
    assert 'TXVAR never absent' in raw, name
    row=base[name]['native']; fixed=(R/'raw-fixed'/f'{name}.txt').read_text()
    assert len(row['transactions'])==3, name
    # Every fresh transaction starts without prior TX state; each phase call still completes.
    assert fixed.count('FRESH retained=0')==3, name
    assert fixed.count('RETURN Continue')==6, name
    assert 'RETAINED 0 id=977201' not in fixed, name
    if name.startswith('reconstructed-large'):
        assert 'RETAINED 0 id=977202' in fixed, name
        assert 'RETAINED 1 id=977203' in fixed, name
        assert 'RETAINED 2 id=977205' in fixed, name
        assert 'TXVAR picked present ""' in fixed, name
        assert 'TXVAR empty present ""' in fixed, name
(R/'fixed-assertions.txt').write_text('PASS six missing-TX controls: native omission reproduced; corrected Rust omits only event; all six load; fresh state and six phase returns retained. Four reconstructed larger cases preserve later IDs 977202/977203/977205 and present-empty TX readbacks.\n')
print((R/'fixed-assertions.txt').read_text(),end='')
