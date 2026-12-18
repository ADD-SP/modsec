"""Finite local author comparison; no traffic, external inputs or instrumentation."""
import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parent
out = root / 'paired'
out.mkdir(exist_ok=True)
base = (root / 'base.conf').read_text()
rows = []
for value in ['maple', 'birch', '', None]:
    for target in ['ARGS_GET:tree', 'ARGS_GET:/^tree$/']:
        for op in ['@rx ^(maple|cedar)$', '@streq maple']:
            for update in ['', 'SecRuleUpdateTargetByMsg plant-label TX:LeAf\n',
                           'SecRuleUpdateTargetByMsg other-label TX:LeAf\n']:
                n = len(rows)
                conf = base.replace('ARGS_GET:tree', target).replace('@rx ^(maple|cedar)$', op)
                if value is None:
                    conf = '\n'.join(line for line in conf.splitlines() if not line.startswith('SecAction')) + '\n'
                else:
                    conf = conf.replace('TX.leaf=maple', 'TX.leaf=' + (value if value else '%{TX.absent}'))
                conf += update
                path = out / f'{n:03}.conf'
                path.write_text(conf)
                rows.append(path)
differences = []
count = 0
with (root / 'native-after.txt').open('w') as native, (root / 'rust-after.txt').open('w') as rust:
    for path in rows:
        for uri in ['/plants?tree=cedar', '/plants?tree=maple', '/plants?tree=birch',
                    '/plants', '/plants?tree=cedar&tree=maple']:
            key = path.name + ' ' + uri
            a = subprocess.run(['/tmp/t2681-native', str(path), uri], capture_output=True, text=True, check=True)
            b = subprocess.run(['target/debug/examples/query_tx_append', str(path), uri], capture_output=True, text=True, check=True)
            native.write(key + '\n' + a.stdout)
            rust.write(key + '\n' + b.stdout)
            assert 'LOAD 1' in a.stdout, (key, a.stdout)
            assert 'LOAD true' in b.stdout, (key, b.stdout)
            am = [line for line in a.stdout.splitlines() if line.startswith('MSG ')]
            bm = [line for line in b.stdout.splitlines() if line.startswith('MSG ')]
            if path.name == '001.conf' and uri == '/plants?tree=cedar':
                expected = ['MSG plant-label|TX:LeAf|maple|ARGS_GET:tree|cedar',
                            'MSG readback|maple|2|TX:LeAf|maple|ARGS_GET:tree|cedar']
                assert am == expected and bm == expected, (am, bm)
            if am != bm:
                assert 'SecRuleUpdateTargetByMsg plant-label TX:LeAf' not in path.read_text(), (key, am, bm)
                differences.append((key, am, bm))
            count += 1
(root / 'differences.txt').write_text('\n'.join(map(str, differences)) + '\n')
print(f'{count} transactions, {len(rows)} configurations, {len(differences)} message differences')
