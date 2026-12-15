#!/usr/bin/env python3
"""Build/verify source-only provenance for the offline CRS initial profile."""
import argparse, hashlib, json
from pathlib import Path
import profile as generated

HARNESS = ('tests/regression/README.md','tests/regression/conftest.py','tests/regression/config.ini')
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def create(crs, output, version="4.31.0"):
    if version != '4.31.0': raise ValueError(f'expected CRS 4.31.0, got {version}')
    crs=crs.resolve(); p=output.parent/'generated-load-profile.conf'
    generated.write_profile(crs,p)
    setup=crs/'crs-setup.conf.example'
    missing=[x for x in HARNESS if not (crs/x).is_file()]
    if missing: raise FileNotFoundError('missing official harness metadata: '+', '.join(missing))
    config_text=(crs/'tests/regression/config.ini').read_text()
    if '[modsec3-nginx]' not in config_text or 'log_location_linux = tests/logs/modsec3-nginx/error.log' not in config_text:
        raise ValueError('unexpected or incomplete modsec3-nginx harness configuration')
    harness={x:sha(crs/x) for x in HARNESS}
    lines=[x.removeprefix('Include ') for x in p.read_text().splitlines()]
    lines=[str(Path(x).resolve().relative_to(crs)) for x in lines]
    manifest={
      'schema':'crs-offline-initial-profile-v1',
      'crs_version':'4.31.0','upstream_commit':'af4996c059bb1bdfc269f685b5c816d33027f242',
      'source_root':str(crs),
      'profile_generator':'verification/crs_offline/profile.py',
      'generated_profile_sha256':sha(p),
      'ordered_includes':[x.removeprefix('Include ') for x in lines],
      'sources':{'crs-setup.conf.example':sha(setup), **{f'rules/{n}':sha(crs/'rules'/n) for n in generated.RULES}},
      'official_harness_configuration':{
        'provenance':'tests/regression/README.md requirements and SecAction 900005; conftest.py --config default; config.ini selected modsec3-nginx section',
        'source_sha256':harness,
        'selected_profile':'modsec3-nginx (explicitly selected for this manifest; upstream default is modsec2-apache)',
        'log_location_linux':'tests/logs/modsec3-nginx/error.log',
        'initial_settings':{'rule_engine':'DetectionOnly','blocking_paranoia_level':'4','crs_validate_utf8_encoding':'1','arg_name_length':'100','arg_length':'400','total_arg_length':'64000','max_num_args':'255','max_file_size':'64100','combined_file_sizes':'65535','remove_rule_id':'910000'},
        'source_rule_id':'900005','harness_setup_injection':'documented in README as a rule to add to crs-setup.conf; presence/application in installed setup unavailable and not inferred'
      },
      'generated_load_profile_difference':'Generated load profile includes setup example then 27 ordered rule files. Official FTW harness specifies DetectionOnly and SecAction 900005 tuning but does not establish that these settings are applied in the generated native profile; no substitution/application is claimed.',
      'availability':'Installed engine runtime setup/configuration not independently queried by this source-only manifest; effective applied settings unavailable. Fail closed for claims of applied state.'}
    output.write_text(json.dumps(manifest,indent=2,sort_keys=True)+'\n')
def main():
 p=argparse.ArgumentParser(); p.add_argument('crs',type=Path); p.add_argument('output',type=Path); p.add_argument('--version',default='4.31.0'); a=p.parse_args(); create(a.crs,a.output,a.version)
if __name__=='__main__': main()
