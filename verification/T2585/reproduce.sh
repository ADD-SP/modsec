#!/usr/bin/env bash
# Run from the exact product checkout; only the checked-in synthetic fixtures.
set -euo pipefail
out=${1:?output directory required}
test ! -e "$out" || { echo "Output directory must be fresh" >&2; exit 2; }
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
shared=pathlib.Path('verification/T2585/shared')
excluded={f'{form}-space-value' for form in ('action','rule')}
paths=[path for path in sorted(shared.glob('*.conf')) if path.stem not in excluded]
assert len(paths)==42, 'Unexpected fixture count; update the explicit scoped manifest'
accepted_names={f'{form}-{name}' for form in ('action','rule') for name in (
    'computed','eof','missing','named','terminal-blank','terminal-crlf',
    'terminal-lf','terminal-padding-none','terminal-padding',
    'terminal-comment','terminal-word','terminal-directive')}
assert len(accepted_names)==24
for path in paths:
    for engine,exe in [('native',str(out/'native')),('rust',rust)]:
        result=subprocess.run([exe,str(path)],capture_output=True,check=True)
        (out/(path.stem+'.'+engine+'.stdout')).write_bytes(result.stdout)
        (out/(path.stem+'.'+engine+'.stderr')).write_bytes(result.stderr)
for fixture in paths:
    path=out/(fixture.stem+'.native.stdout')
    native=path.read_text().splitlines()
    rust=path.with_name(path.name.replace('.native.','.rust.')).read_text().splitlines()
    loads=[int(line.rsplit(' load=',1)[1]) for line in native if line.startswith('case=')]
    assert len(loads)==1, path.name
    accepted=loads[0]>0
    assert accepted==(fixture.stem in accepted_names), path.name
    assert accepted == (rust[0]=='accepted'), path.name
    relevant=lambda lines: [line for line in lines if line.startswith(('resource-hex=','id='))]
    assert relevant(native)==relevant(rust), path.name
    nph=[line for line in native if line.startswith('method=')]
    rph=[line for line in rust if line.startswith('method=')]
    assert len(nph)==len(rph)==(3 if accepted else 0), path.name
    assert all('uri=1 phase1=1 phase2=1' in line for line in nph), path.name
    assert all('phase1=Continue phase2=Continue' in line for line in rph), path.name
    if accepted:
        assert len([line for line in native if line.startswith('resource-hex=')])==3, path.name
        if b"msg:'garden'" in fixture.read_bytes():
            assert any(line.startswith('id=') and 'msg-hex=67617264656e' in line for line in native), path.name
    print(path.stem, 'accepted' if accepted else 'rejected', 'paired observations agree')
PY
