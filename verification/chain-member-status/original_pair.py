#!/usr/bin/env python3
"""Replay only the four unchanged, inert issue-2423 originals in existing isolation."""
import json
from pathlib import Path
import subprocess
import sys

repo = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(repo / 'verification/modsecurity-regression'))
import adapt
import execute
import full_inventory
import paired

output = Path(sys.argv[1]).resolve()
rust = Path(sys.argv[2]).resolve()
output.mkdir(parents=True, exist_ok=False)
flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
native = output / 'native'
subprocess.run(['g++', '-std=c++17', str(repo / 'verification/modsecurity-regression/native.cpp'), *flags, '-o', str(native)], check=True)
pcre = output / 'pcre-match'
flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'libpcre2-8'], text=True).split()
subprocess.run(['g++', '-std=c++17', '-DMODSECURITY_REG_PREDICATES', str(execute.matcher.PCRE_HELPER), *flags, '-o', str(pcre)], check=True)
execute.matcher._pcre_helper = pcre
source = Path('/opt/modsecurity-3.0.17/test/test-cases/regression/issue-2423-msg-in-chain.json')
assert source.read_bytes() == (Path(__file__).parent / 'original.json').read_bytes()
_, records = adapt.stage(source, source.parent)
assert len(records) == 4
runner = full_inventory.IsolatedRunner(output, [rust, native])
try:
    results = [paired.replay(record, rust, native, full=runner) for record in records]
    (output / 'results.jsonl').write_text(''.join(json.dumps(record) + '\n' for record in results))
finally:
    runner.close()
