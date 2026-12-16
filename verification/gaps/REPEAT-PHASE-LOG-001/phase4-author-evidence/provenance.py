import pathlib,tarfile,hashlib,json,tomllib,datetime
R=pathlib.Path('/workspace'); O=pathlib.Path(__file__).parent
h=lambda b:hashlib.sha256(b).hexdigest()
source=pathlib.Path('/opt/modsecurity-3.0.17'); checked=0;differences=[];headers=0
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as t:
    for f in t:
        parts=pathlib.PurePosixPath(f.name).parts
        if not f.isfile() or len(parts)<2:continue
        rel=pathlib.Path(*parts[1:])
        if rel.suffix not in ['.c','.cc','.cpp','.h','.hpp','.hh','.l','.ll','.y','.yy']:continue
        data=t.extractfile(f).read(); p=source/rel
        checked+=1
        if not p.exists() or p.read_bytes()!=data:differences.append(str(rel))
        if str(rel).startswith('headers/modsecurity/'):
            installed=pathlib.Path('/usr/local/include')/pathlib.Path(*rel.parts[1:])
            if installed.exists():
                headers+=1
                if installed.read_bytes()!=data:differences.append('installed:'+str(rel))
print('Native release source files checked:',checked,'installed headers checked:',headers)
print('Differences:',json.dumps(differences))
assert not differences
lock=tomllib.loads((R/'Cargo.lock').read_text())
parent=(O/'parent/Cargo.lock').read_bytes()
assert parent==(R/'Cargo.lock').read_bytes()
print('Task base and head Cargo.lock identical SHA256:',h(parent))
# Read only existing published advisory metadata; no external requests or advisory descriptions.
metadata=R/'verification/gaps/T1539-NOMATCH-PUBLIC-001-evidence/advisory-metadata.json'
m=json.loads(metadata.read_text())
summary={'source_path':str(metadata.relative_to(R)),'sha256':h(metadata.read_bytes()),'entries':m.get('entries',[]),'note':'Previously fetched published metadata, reused offline; no current network freshness claim.'}
(O/'raw/native-advisory-metadata.json').write_text(json.dumps(summary,indent=2)+'\n')
rust=R/'verification/gaps/T1485-protocol-base/advisory-check.json'
a=json.loads(rust.read_text());mapped={(v['name'],v['version']):v for v in a}
summary=[]
for p in lock['package']:
    if p.get('source','').startswith('registry+'):
        v=mapped.get((p['name'],p['version']))
        summary.append({'name':p['name'],'version':p['version'],'source':p['source'],'checksum':p['checksum'],'cached_advisory_status':v.get('status') if v else 'not covered','cached_published_advisories_count':len(v.get('published_advisories',[])) if v else None})
(O/'raw/rust-dependency-review.json').write_text(json.dumps({'metadata_source':str(rust.relative_to(R)),'metadata_sha256':h(rust.read_bytes()),'no_current_freshness_claim':True,'packages':summary},indent=2)+'\n')
print('Registry dependency versions:',len(summary),'covered by saved published metadata:',sum(x['cached_advisory_status']=='ok' for x in summary))
print('No dependencies added or upgraded. No new dependency admission is claimed. Consumer lock fixes existing dependencies.')
registry=pathlib.Path('/usr/local/cargo/registry/src/index.crates.io-1949cf8c6b5b557f')
licenses=[]
for p in summary:
    manifest=registry/f"{p['name']}-{p['version']}"/'Cargo.toml'
    d=tomllib.loads(manifest.read_text())['package']
    licenses.append({k:d.get(k) for k in ['name','version','license','license-file','repository']})
(O/'raw/rust-licenses-sources.json').write_text(json.dumps(licenses,indent=2)+'\n')
(O/'raw/native-LICENSE.txt').write_bytes((source/'LICENSE').read_bytes())
print('Native source Apache-2.0 LICENSE retained; existing Rust manifest license/source metadata retained.')
