#!/usr/bin/env python3
"""Compile these exact public clients against an explicitly selected clean checkout.
No rules or transactions are generated/changed; both clients open the same files.
"""
import argparse, json, pathlib, subprocess, shutil
p=argparse.ArgumentParser();p.add_argument('--source',required=True);p.add_argument('--label',required=True);p.add_argument('--reference',action='store_true');a=p.parse_args()
r=pathlib.Path(__file__).resolve().parent; source=pathlib.Path(a.source).resolve()
assert a.label.replace('-','').isalnum()
rev=subprocess.check_output(['git','-C',str(source),'rev-parse','HEAD'],text=True).strip()
build=r/('build-'+a.label);build.mkdir(exist_ok=True)
manifest='[package]\nname="t2151-public-pair"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path='+json.dumps(str(source/'crates/modsec'))+'}\n[[bin]]\nname="t2151-public-pair"\npath='+json.dumps(str(r/'client/main.rs'))+'\n'
(build/'Cargo.toml').write_text(manifest);shutil.copyfile(r/'client/Cargo.lock',build/'Cargo.lock')
env=__import__('os').environ.copy();env['CARGO_TARGET_DIR']=str(r/'target')
cmd=['cargo','build','--offline','--locked','--manifest-path',str(build/'Cargo.toml')]
with (r/'records'/('rust-build-'+a.label+'.txt')).open('w') as f:subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT,check=True)
(r/'records'/('endpoint-'+a.label+'.txt')).write_text(rev+'\n'+json.dumps(cmd)+'\n')
if a.reference:
 flags=subprocess.check_output(['pkg-config','--cflags','--libs','modsecurity'],text=True).split()
 subprocess.run(['c++','-std=c++17',str(r/'client/reference.cc'),*flags,'-o',str(r/'reference')],check=True)
for path in sorted((r/'rules').glob('*.conf')):
 clients=[(a.label,r/'target/debug/t2151-public-pair')]
 if a.reference:clients.append(('reference',r/'reference'))
 for name,exe in clients:
  with (r/'records'/f'{name}-{path.stem}.txt').open('w') as out,(r/'records'/f'{name}-{path.stem}.stderr').open('w') as err:
   subprocess.run([str(exe),str(path),str(r/'transactions.txt')],stdout=out,stderr=err,check=True)
