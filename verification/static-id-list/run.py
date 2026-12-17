#!/usr/bin/env python3
"""Replay only the ten checked-in synthetic fixtures through public APIs."""
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CASES = ('control', 'single', 'list', 'separate', 'range', 'mixed', 'boundary', 'repeated', 'minimal', 'invalid')

def run(args, **kw):
    return subprocess.run(args, check=True, text=True, **kw)

flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
with tempfile.TemporaryDirectory(prefix='garden-id-list-') as tmp:
    binary = str(Path(tmp) / 'native')
    run(['g++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(HERE / 'native.cpp'), *flags, '-o', binary])
    with (HERE / 'evidence/native.raw').open('w') as output:
        for name in CASES:
            output.write(f'case={name}\n')
            output.flush()
            run([binary, str(HERE / f'{name}.conf')], stdout=output, cwd=tmp)
with (HERE / 'evidence/rust-after.raw').open('w') as output:
    run(['cargo', 'run', '-p', 'modsec', '--locked', '--example', 'static_id_list'], cwd=ROOT, stdout=output)
