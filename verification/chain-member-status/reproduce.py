#!/usr/bin/env python3
"""Temporary offline public-API status probe; not a compatibility gate/tool."""
import json
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parent
output = Path(sys.argv[1])
output.mkdir(parents=True, exist_ok=False)
flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
subprocess.run(['c++', '-Wall', '-Wextra', '-Werror', str(root / 'native.cpp'), *flags,
                '-Wl,-rpath,/usr/local/lib', '-o', str(output / 'native')], check=True)
results = []
for case in json.loads((root / 'controls.json').read_text()):
    result = subprocess.run([str(output / 'native'), str(root / (case['name'] + '.conf'))], text=True, capture_output=True, check=True)
    results.append(dict(case, stdout=result.stdout, stderr=result.stderr))
(output / 'native.json').write_text(json.dumps(results, indent=2) + '\n')
for case in results:
    assert f"status={case['expected_status']} " in case['stdout'], case
