#!/usr/bin/env python3
"""Read-only, evidence-bound preparation report for the pinned CRS host profile.

This deliberately does not run entrypoint scripts or claim that a partial profile
is an effective ModSecurity configuration.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path

FILES = [
    'profile.json', 'host/docker-entrypoint.sh', 'host/entrypoint.d/95-configure-rules.sh',
    'host/entrypoint.d/configure-rules.v4.conf', 'host/modsecurity/setup.conf',
    'host/modsecurity/modsecurity.conf', 'host/modsecurity/modsecurity-override.conf',
    'host/modsecurity/crs-setup.conf', 'host/oracle-load.txt', 'host/nginx-build.txt',
    'host/entrypoint.d/20-envsubst-on-templates.sh',
    'host/entrypoint.d/90-copy-modsecurity-config.sh',
]

STARTUP_FILES = [
    'host/docker-entrypoint.sh',
    'host/entrypoint.d/20-envsubst-on-templates.sh',
    'host/entrypoint.d/90-copy-modsecurity-config.sh',
    'host/entrypoint.d/94-activate-plugins.sh',
    'host/entrypoint.d/95-configure-rules.sh',
    'host/entrypoint.d/configure-rules.v4.conf',
]

# SHA-256 of the Appendix A image's SHA256SUMS. The colocated manifest is not
# an independent trust anchor; its entries are usable only when this digest
# matches. This binds file hashes without claiming direct Git provenance.
PINNED_MANIFEST_SHA256 = 'e61dcc37d1616f3262c17d0f6129e233d1fb78a20e252ada0a640558a332adeb'

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def prepare(root):
    root = Path(root)
    sums = {}
    manifest = root / 'SHA256SUMS'
    manifest_hash = digest(manifest) if manifest.is_file() else None
    manifest_verified = manifest_hash == PINNED_MANIFEST_SHA256
    if manifest_verified:
        for line in manifest.read_text().splitlines():
            if line.strip():
                sha, name = line.split(None, 1); sums[name.lstrip('* ')] = sha
    sources = {}
    unresolved = []
    for rel in dict.fromkeys(FILES + STARTUP_FILES):
        p = root / rel
        if not p.is_file():
            unresolved.append({'field': rel, 'reason': 'required pinned source file is absent'})
            continue
        actual = digest(p); expected = sums.get('/opt/crs-reference/' + rel) if manifest_verified else None
        sources[rel] = {'sha256': actual, 'manifest_sha256': expected,
                        'manifest_match': manifest_verified and expected == actual}
        if expected != actual:
            unresolved.append({'field': rel, 'reason': 'source hash absent from or differs from SHA256SUMS'})
    if not manifest_verified:
        unresolved.append({'field': 'SHA256SUMS', 'reason':
                           'manifest is absent or differs from the independently pinned SHA-256'})
    profile_path = root / 'profile.json'
    # Unverified metadata must never be promoted as evidence-backed values.
    profile_verified = sources.get('profile.json', {}).get('manifest_match', False)
    profile = (json.loads(profile_path.read_text())
               if profile_verified and profile_path.is_file() else {})
    env = profile.get('environment', {})
    start_path = root / 'host/entrypoint.d/95-configure-rules.sh'
    start = (start_path.read_text() if sources.get(
        'host/entrypoint.d/95-configure-rules.sh', {}).get('manifest_match', False) else '')
    setup = root / 'host/modsecurity/setup.conf'
    setup_verified = sources.get('host/modsecurity/setup.conf', {}).get('manifest_match', False)
    setup_text = setup.read_text() if setup_verified else ''
    # This is the literal, hash-bound template topology. Keep it distinct from
    # a runtime expansion: the pinned reference has no generated container tree.
    topology = []
    for line in setup_text.splitlines():
        stripped = line.strip()
        if stripped.startswith('Include '):
            topology.append(stripped.removeprefix('Include ').strip())
    # These are source-level transformation dependencies, not values silently
    # defaulted by this reader. profile.json describes the image environment;
    # it does not prove the exact process environment at entrypoint execution.
    verified_startup = [name for name in STARTUP_FILES
                        if sources.get(name, {}).get('manifest_match', False)]
    startup_complete = len(verified_startup) == len(STARTUP_FILES)
    # Record root dispatch semantics from the pinned source without executing it.
    entrypoint_text = ((root / 'host/docker-entrypoint.sh').read_text()
        if sources.get('host/docker-entrypoint.sh', {}).get('manifest_match', False) else '')
    dispatch_contract = [line.strip() for line in entrypoint_text.splitlines()
        if 'sort -V' in line or 'find "/docker-entrypoint.d/"' in line or 'exec "$@"' in line]
    transform_source = ('\n'.join((root / name).read_text() for name in verified_startup)
                        if startup_complete else '')
    referenced = (sorted({braced or plain for braced, plain in re.findall(
        r'\$\{([A-Z][A-Z0-9_]*)\}|\$([A-Z][A-Z0-9_]*)', transform_source)})
                  if startup_complete else None)
    # Shell locals written in uppercase are not process inputs.
    if referenced is not None:
        # These are shell-local values established by the startup program,
        # not inputs supplied by the container environment.
        referenced = [name for name in referenced
                      if name not in {'CRS_VERSION', 'DIRECTORY', 'ME'}]
    missing_from_profile = (sorted(set(referenced) - set(env)) if referenced is not None else None)
    config_facts = {}
    ordered_directives = []
    for rel in ('host/modsecurity/modsecurity.conf',
                'host/modsecurity/modsecurity-override.conf',
                'host/modsecurity/crs-setup.conf'):
        p = root / rel
        if p.is_file() and sources.get(rel, {}).get('manifest_match', False):
            directives = []
            for line in p.read_text().splitlines():
                stripped = line.strip()
                if stripped and not stripped.startswith('#') and stripped.split(None, 1)[0].startswith('Sec'):
                    directives.append(stripped)
                    ordered_directives.append({'source': rel, 'directive': stripped})
            config_facts[rel] = directives
    # Preserve facts separately from claims about the transformed runtime tree.
    values = {'environment.MODSEC_RULE_ENGINE': env.get('MODSEC_RULE_ENGINE'),
              'environment.BLOCKING_PARANOIA': env.get('BLOCKING_PARANOIA'),
              'startup.rule_engine_is_transformed_by_95_configure_rules': 'MODSEC_RULE_ENGINE' in start,
              'setup.template_include_order': topology if setup_verified else None,
              'startup_environment_references': referenced,
              'startup_dispatch_contract': dispatch_contract if entrypoint_text else None,
              'oracle_load_receipt': ((root / 'host/oracle-load.txt').read_text().strip()
                  if sources.get('host/oracle-load.txt', {}).get('manifest_match', False) else None),
              'startup_references_missing_from_profile': missing_from_profile,
              'source_configuration_directives': config_facts,
              # The setup template includes the two base configuration files
              # before CRS setup. Preserve their textual order rather than
              # presenting a flattened list as a parser's effective state.
              'source_configuration_directives_in_order': ordered_directives,
              'source_sec_rule_engine_directives': [x for x in ordered_directives
                  if x['directive'].startswith('SecRuleEngine ')],
              'blocking_paranoia_is_a_crs_transaction_setting': env.get('BLOCKING_PARANOIA'),
              'engine_mode_is_not_derived_from_blocking_paranoia': True}
    if not setup_verified:
        unresolved.append({'field': 'setup.template_include_order', 'reason': 'setup.conf is missing or does not match SHA256SUMS; topology is not evidence-backed'})
    if not startup_complete:
        unresolved.append({'field': 'startup_environment_references', 'reason': 'one or more startup sources are missing or fail SHA256SUMS; aggregate transformations are not evidence-backed'})
    if not dispatch_contract:
        unresolved.append({'field': 'startup_dispatch_contract', 'reason': 'root entrypoint is absent or fails SHA256SUMS'})
    unresolved += [
        {'field': 'generated setup_conf_path contents', 'reason': 'startup 90-copy/20-envsubst/95-configure-rules transformations are not materialized; the source reference does not contain the container template tree or generated setup file'},
        {'field': 'entrypoint process environment', 'reason': 'profile.json is declared image metadata, not a captured process environment; startup references absent from profile: ' + (', '.join(missing_from_profile) if missing_from_profile is not None else 'unavailable (startup sources unverified)')},
        {'field': 'complete effective include expansion', 'reason': 'include targets, wildcard expansion, plugins and runtime filesystem ordering are not captured by the host setup template'},
        {'field': 'effective engine mode and CRS transaction settings', 'reason': 'source environment is evidence, not proof of final parsed directives or loaded rules'},
    ]
    return {'schema': 'crs-offline-host-preparation/v1', 'status': 'partial_not_effective',
            'reference': str(root), 'manifest': {'sha256': manifest_hash,
                'pinned_sha256': PINNED_MANIFEST_SHA256, 'verified': manifest_verified},
            'source_files': sources, 'provable_values': values,
            'unresolved': unresolved, 'execution_performed': False}

def main():
    ap=argparse.ArgumentParser(description=__doc__); ap.add_argument('reference', type=Path)
    ap.add_argument('-o','--output',type=Path); a=ap.parse_args()
    result=prepare(a.reference); rendered=json.dumps(result,indent=2,sort_keys=True)+'\n'
    if a.output: a.output.write_text(rendered)
    else: print(rendered,end='')
if __name__ == '__main__': main()
