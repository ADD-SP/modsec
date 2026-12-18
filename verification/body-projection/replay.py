"""Run identical local public-API synthetic cases; retain raw outputs, not verdicts."""
import pathlib
import subprocess
import sys
root = pathlib.Path(__file__).resolve().parents[2]
out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
cases = [(name, config, req_type, res_type, req, res)
    for name, config, req_type, res_type, req, res in [
        ('normal', 'normal', 'text/plain', 'text/plain', 'apple', 'apple'),
        ('empty', 'normal', 'text/plain', 'text/plain', '', ''),
        ('urlencoded', 'normal', 'application/x-www-form-urlencoded', 'text/plain', 'apple', 'apple'),
        ('unselected', 'normal', 'text/plain', 'application/octet-stream', 'apple', 'apple'),
        ('disabled', 'disabled', 'text/plain', 'text/plain', 'apple', 'apple'),
        ('partial', 'partial', 'text/plain', 'text/plain', 'apple', 'apple'),
        ('partial-enabled', 'partial-enabled', 'text/plain', 'text/plain', 'apple', 'apple'),
        ('reject-enabled', 'reject-enabled', 'text/plain', 'text/plain', 'apple', 'apple'),
        ('prefix', 'prefix', 'text/plain', 'text/plain', 'apple', 'apple'),
        ('negative', 'normal', 'text/plain', 'text/plain', 'pear', 'pear'),
        ('reject', 'reject', 'text/plain', 'text/plain', 'apple', 'apple'),
    ]]
cases.append(('skip-request-body', 'normal', 'text/plain', 'text/plain', 'apple', 'apple', '--skip-request-body'))
for path in sorted((root / 'verification/body-projection').glob('load-*.conf')):
    cases.append((path.stem, path.stem, 'text/plain', 'text/plain', 'apple', 'apple'))
for name, config, *inputs in cases:
    for engine, command in [('native', ['/tmp/body-native']), ('rust', [str(root / 'target/debug/examples/body_projection_replay')])]:
        command += [str(root / f'verification/body-projection/{config}.conf'), *inputs]
        run = subprocess.run(command, capture_output=True, check=False)
        (out / f'{name}.{engine}.stdout').write_bytes(run.stdout)
        (out / f'{name}.{engine}.stderr').write_bytes(run.stderr)
        (out / f'{name}.{engine}.exit').write_text(str(run.returncode) + '\n')
        if run.returncode:
            raise SystemExit(f'harness failed: {name} {engine} {run.returncode}')
print(f'recorded {len(cases)} paired cases')
