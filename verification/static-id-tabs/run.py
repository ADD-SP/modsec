#!/usr/bin/env python3
"""Replay only this increment's fixed synthetic plant fixtures, offline."""
from pathlib import Path
import subprocess
import tempfile
import sys
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CASES = ('minimal', 'single', 'tabs', 'spaces', 'tab-space', 'space-tab', 'range', 'range-tab', 'repeated', 'invalid')
assert sys.argv[1] in ('before', 'after')
if sys.argv[1] == 'before':
    flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
    with tempfile.TemporaryDirectory(prefix='plant-tabs-') as tmp:
        binary = str(Path(tmp) / 'native')
        subprocess.run(['g++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(HERE / 'native.cpp'), *flags, '-o', binary], check=True)
        with (HERE / 'evidence/native.raw').open('w') as out:
            for name in CASES:
                out.write(f'case={name}\n'); out.flush()
                subprocess.run([binary, str(HERE / f'{name}.conf')], stdout=out, cwd=tmp, check=True)
with (HERE / 'evidence' / f'rust-{sys.argv[1]}.raw').open('w') as out:
    subprocess.run(['cargo', 'run', '-p', 'modsec', '--locked', '--offline', '--example', 'static_id_tabs'], cwd=ROOT, stdout=out, check=True)
