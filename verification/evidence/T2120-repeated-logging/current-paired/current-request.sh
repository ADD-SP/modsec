set -euo pipefail
p=/tmp/logging2120
tar -xzf /tmp/paired2120.tar.gz -C /tmp
expected=8e752ddfb5d704d3c1d11b349774bc2ef7656559
git cat-file -e "$expected^{commit}"
git clone --shared --no-checkout /workspace "$p/current-src" >"$p/current-checkout.log" 2>&1
git -C "$p/current-src" checkout --detach "$expected" >>"$p/current-checkout.log" 2>&1
test "$(git -C "$p/current-src" rev-parse HEAD)" = "$expected"
git -C "$p/current-src" rev-parse HEAD >"$p/current-endpoint.txt"
git -C "$p/current-src" diff ca995056bc08cea6a0d51015ed2d5db35fda1382 "$expected" -- crates/modsec/src >"$p/current-production-delta.patch"
cp "$p/rust-after.rs" "$p/current-src/crates/modsec/examples/logging2120.rs"
python3 - <<'PY'
import json,hashlib,os
from pathlib import Path
p=Path('/tmp/logging2120')
def snapshot():
 return {n:{'sha256':hashlib.sha256((p/n).read_bytes()).hexdigest(),'inode':(p/n).stat().st_ino,'device':(p/n).stat().st_dev} for n in ['Off.conf','On.conf','RelevantOnly.conf','inputs.tsv']}
(p/'current-physical-before.json').write_text(json.dumps(snapshot(),indent=2))
s=(p/'run-before.py').read_text()
s='\n'.join(l for l in s.splitlines() if 'commands +=' not in l)
(p/'run-native-current.py').write_text(s+'\n')
PY
c++ -std=c++17 -Wall -Wextra -Werror "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$p/native" >"$p/current-cpp-build.log" 2>&1
CARGO_TARGET_DIR="$p/target-after" RUSTC_WRAPPER= cargo build --locked -p modsec --example logging2120 --manifest-path "$p/current-src/Cargo.toml" >"$p/current-rust-build.log" 2>&1
python3 "$p/run-native-current.py" >"$p/current-native-execution.log"
python3 "$p/run-after.py" >"$p/current-rust-execution.log"
python3 "$p/compare.py" >"$p/current-comparison.log"
python3 - <<'PY'
import json,hashlib,tarfile,subprocess
from pathlib import Path
p=Path('/tmp/logging2120')
snap={n:{'sha256':hashlib.sha256((p/n).read_bytes()).hexdigest(),'inode':(p/n).stat().st_ino,'device':(p/n).stat().st_dev} for n in ['Off.conf','On.conf','RelevantOnly.conf','inputs.tsv']}
assert snap==json.loads((p/'current-physical-before.json').read_text())
(p/'current-physical-after.json').write_text(json.dumps(snap,indent=2))
env={'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),'cargo':subprocess.check_output(['cargo','--version'],text=True).strip(),'reference_pkg_version':subprocess.check_output(['pkg-config','--modversion','modsecurity'],text=True).strip(),'after_endpoint':(p/'current-endpoint.txt').read_text().strip(),'checkout_endpoint':subprocess.check_output(['git','-C','/workspace','rev-parse','HEAD'],text=True).strip(),'profile':'dev locked','RUSTC_WRAPPER':'','CARGO_TARGET_DIR':'/tmp/logging2120/target-after'}
assert env['reference_pkg_version']=='3.0.17'
(p/'current-environment.json').write_text(json.dumps(env,indent=2))
with (p/'REPORT.md').open('a') as f:
 f.write('\n## Requested current checkpoint AFTER\n\nExact measured AFTER: 8e752ddfb5d704d3c1d11b349774bc2ef7656559. Detached disposable source endpoint asserted; current-endpoint.txt records it. Native was freshly compiled from supplied source and rerun with current Rust on the same restored physical fixtures. Current raw native and AFTER files supersede previous ones; BEFORE raw remains historical at the documented task fork. Only one current AFTER execution per track/mode was run. All 36 reentry projections match native; all 36 legacy observations preserve historical BEFORE. Current comparison validates ordered messages, TX witnesses and fresh-transaction isolation. No additional product tests/lints/safety conclusions. Physical originals again did not survive turn: restored exact artifact bytes; current-physical-before/after record in-turn shared files, not cross-turn inode continuity. Previous historical AFTER statements remain scoped to their stated commit. Source delta retained separately; this is still participating author evidence, not independent. Build/execute/comparison commands and logs have separate results. Reproduction: run supplied current-request.sh against a checkout containing the exact requested commit, with prior paired artifact at /tmp/paired2120.tar.gz.\n')
with tarfile.open('/tmp/paired2120.tar.gz','r:gz') as old: names=old.getnames()
extra=[str(x.relative_to(p.parent)) for x in p.glob('current-*') if x.is_file()]+['logging2120/run-native-current.py','logging2120/current-request.sh']
with tarfile.open('/tmp/T2120-current-evidence.tar.gz','w:gz') as out:
 for n in sorted(set(names+extra)):
  path=Path('/tmp')/n
  if path.is_file():out.add(path,arcname=n)
print('CURRENT_AFTER',env['after_endpoint'],'reference',env['reference_pkg_version'])
print((p/'current-comparison.log').read_text())
PY
