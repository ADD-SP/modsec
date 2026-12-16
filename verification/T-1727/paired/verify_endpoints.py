from pathlib import Path
import hashlib, subprocess, sys
p=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(__file__).resolve().parent
repo=sys.argv[2] if len(sys.argv)>2 else "/workspace"
before='dfacc32e2b0af527cafeffe9034b1b0fb4b475dc'
after='74d1198e0efc60f70de90d7d597a4d59f6e03486'
def git(*args):return subprocess.check_output(['git','-C',repo,*args])
assert git('rev-parse',after+'^').decode().strip()==before
assert git('merge-base',before,after).decode().strip()==before
for side,sha in [('before',before),('after',after)]:
    print(side,'endpoint',git('rev-parse',sha).decode().strip())
    for f in ['Cargo.toml','Cargo.lock','crates/modsec/Cargo.toml','crates/modsec/src/lib.rs','crates/modsec/src/evaluate.rs','crates/modsec/src/fields.rs']:
        data=git('show',sha+':'+f)
        assert data==(p/side/f).read_bytes(),(side,f)
        print(side,f,hashlib.sha256(data).hexdigest(),'MATCH')
assert (p/'before/Cargo.lock').read_bytes()==(p/'after/Cargo.lock').read_bytes()
print('Exact parent is genuine repaired pre-edit; selected archived source/config/lock bytes verified against Git objects; lock unchanged.')
