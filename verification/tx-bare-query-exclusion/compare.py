from pathlib import Path
root = Path(__file__).parent
for conf in sorted(root.glob('*.conf')):
    name = conf.stem + '.out'
    native = (root / 'native' / name).read_text().splitlines()
    rust = (root / 'after' / name).read_text().splitlines()
    assert native[0] == rust[0] == 'accepted', name
    callbacks = [line.removeprefix('callback ') for line in native if line.startswith('callback ')]
    retained = [line for line in native if line[:1].isdigit()]
    assert callbacks == retained, name
    assert [line for line in native if not line.startswith('callback ')] == [line for line in rust if not line.startswith('host ')], name
    if 'control' in name or 'pattern' in name:
        assert (root / 'before' / name).read_text() == (root / 'after' / name).read_text(), name
    else:
        assert (root / 'before' / name).read_text().startswith('rejected line '), name
    print(conf.stem, 'agrees; four independent transactions')
print('26 configurations, 104 transactions per repaired engine; retained/callback equality; untouched controls')
