from pathlib import Path
p=Path(__file__).parent
files=[f for f in p.rglob('*') if f.is_file() and 'target' not in f.parts]
# No binaries, caches, archives, environment dumps, or native persistent stores.
allowed={'.txt','.rs','.cpp','.py','.sh','.md','.json','.conf','.toml','.lock','.err'}
bad=[str(f.relative_to(p)) for f in files if f.suffix not in allowed]
assert not bad,bad
for f in files:
 b=f.read_bytes(); assert b'\0' not in b,f
print('screened',len(files),'text-only allowlisted files;',sum(f.stat().st_size for f in files),'bytes')
