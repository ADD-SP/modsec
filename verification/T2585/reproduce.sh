#!/usr/bin/env bash
# Run from the exact product checkout; only the checked-in synthetic fixtures.
set -euo pipefail
out=${1:?output directory required}
mkdir -p "$out"
out=$(cd "$out" && pwd)
source_dir=verification/T2585
example=crates/modsec/examples/t2585_pair.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp "$source_dir/rust.rs" "$example"
cargo build --locked -p modsec --example t2585_pair --message-format=json > "$out/build.json" 2> "$out/build.stderr"
python3 - "$out" <<'PY'
import json, pathlib, sys
out=pathlib.Path(sys.argv[1])
for line in (out/'build.json').read_text().splitlines():
    obj=json.loads(line)
    if obj.get('executable'):
        (out/'rust-executable').write_text(obj['executable'])
PY
c++ -std=c++17 "$source_dir/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native"
python3 - "$out" <<'PY'
import pathlib, subprocess, sys
out=pathlib.Path(sys.argv[1])
rust=(out/'rust-executable').read_text()
for path in sorted(pathlib.Path('verification/T2585/shared').glob('*.conf')):
    if 'space-value' in path.name: continue # exploratory nonterminal whitespace, not this fix
    for engine,exe in [('native',str(out/'native')),('rust',rust)]:
        result=subprocess.run([exe,str(path)],capture_output=True,check=True)
        (out/(path.stem+'.'+engine+'.stdout')).write_bytes(result.stdout)
        (out/(path.stem+'.'+engine+'.stderr')).write_bytes(result.stderr)
for path in sorted(out.glob('*.native.stdout')):
    native=path.read_text().splitlines()
    rust=path.with_name(path.name.replace('.native.','.rust.')).read_text().splitlines()
    accepted=any(' load=' in line and ' load=-1' not in line for line in native)
    assert accepted == (rust[0]=='accepted'), path.name
    relevant=lambda lines: [line for line in lines if line.startswith(('resource-hex=','id='))]
    assert relevant(native)==relevant(rust), path.name
    nph=[line for line in native if line.startswith('method=')]
    rph=[line for line in rust if line.startswith('method=')]
    assert len(nph)==len(rph)==(3 if accepted else 0), path.name
    assert all('uri=1 phase1=1 phase2=1' in line for line in nph), path.name
    assert all('phase1=Continue phase2=Continue' in line for line in rph), path.name
    print(path.stem, 'accepted' if accepted else 'rejected', 'paired observations agree')
PY
